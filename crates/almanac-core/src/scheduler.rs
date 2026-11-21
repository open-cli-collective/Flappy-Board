use crate::{
    aircraft_history::AircraftObservation,
    model::{Card, Interrupt, InterruptKind, Presentation, Start},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub use crate::model::OrdinaryShown;

const HOUR_MS: i64 = 60 * 60 * 1_000;
const ORDINARY_HISTORY_MS: i64 = 7 * 24 * HOUR_MS;
const MAX_PENDING_EVENTS: usize = 256;

pub struct OrdinaryPool {
    pub candidates: Vec<Card>,
    pub min_repeat_ms: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Policy {
    pub combined_limit: usize,
    pub aircraft_limit: usize,
    pub aircraft_cooldown_ms: i64,
    pub recovery_ms: i64,
    pub aircraft_dedup_ms: i64,
    pub transition_timeout_ms: i64,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            combined_limit: 24,
            aircraft_limit: 20,
            aircraft_cooldown_ms: 0,
            recovery_ms: 10_000,
            aircraft_dedup_ms: 24 * HOUR_MS,
            // The renderer caps animation at 2s; allow 1s for native IPC delivery.
            transition_timeout_ms: 3_000,
        }
    }
}

#[derive(Clone)]
struct Ordinary {
    card: Card,
    part: usize,
    cursor: usize,
    visit_recorded: bool,
    fallback: bool,
}

struct Event {
    kind: InterruptKind,
    id: String,
    real: bool,
    acknowledged: bool,
    aircraft: Option<AircraftObservation>,
}

struct QueuedEvent {
    event: Interrupt,
    real: bool,
}

struct Active {
    ordinary: Ordinary,
    event: Option<Event>,
    transition_at_ms: i64,
    shown_at_ms: Option<i64>,
    remaining_ms: i64,
    protect_after_ack: bool,
}

/// A clock-driven state machine. Providers enqueue events; the renderer ACKs
/// a sequence only after its transition finishes. No operation performs I/O.
pub struct Scheduler {
    cards: Vec<Card>,
    ordinary_pools: HashMap<String, OrdinaryPool>,
    fallback: Option<Card>,
    ordinary_history: Vec<OrdinaryShown>,
    ordinary_history_changed: bool,
    today: String,
    policy: Policy,
    history: Vec<Start>,
    history_changed: bool,
    events: Vec<QueuedEvent>,
    active: Option<Active>,
    saved: Option<Ordinary>,
    presentation: Option<Presentation>,
    sequence: u64,
    paused: bool,
    paused_at_ms: i64,
    aircraft_enabled: bool,
    space_enabled: bool,
    protected_until_ms: i64,
    last_now_ms: i64,
}

impl Scheduler {
    pub fn new(cards: Vec<Card>, today: String, history: Vec<Start>, now_ms: i64) -> Self {
        Self::with_policy(cards, today, history, now_ms, Policy::default())
    }

    pub fn with_policy(
        cards: Vec<Card>,
        today: String,
        history: Vec<Start>,
        now_ms: i64,
        mut policy: Policy,
    ) -> Self {
        policy.aircraft_cooldown_ms = policy.aircraft_cooldown_ms.max(0);
        policy.aircraft_dedup_ms = policy.aircraft_dedup_ms.max(HOUR_MS);
        policy.recovery_ms = policy.recovery_ms.max(0);
        policy.transition_timeout_ms = policy.transition_timeout_ms.max(1);
        let mut scheduler = Self {
            cards: Vec::new(),
            ordinary_pools: HashMap::new(),
            fallback: None,
            ordinary_history: Vec::new(),
            ordinary_history_changed: false,
            today: today.clone(),
            policy,
            history,
            history_changed: false,
            events: Vec::new(),
            active: None,
            saved: None,
            presentation: None,
            sequence: 0,
            paused: false,
            paused_at_ms: now_ms,
            aircraft_enabled: true,
            space_enabled: true,
            protected_until_ms: i64::MIN,
            last_now_ms: now_ms,
        };
        scheduler.set_catalog(cards, today);
        scheduler.prune_history(now_ms);
        scheduler.show_index(0, false, now_ms);
        scheduler
    }

    pub fn presentation(&self) -> Option<&Presentation> {
        self.presentation.as_ref()
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn can_poll_aircraft(&self) -> bool {
        self.aircraft_enabled && !self.paused && self.has_ordinary_catalog()
    }

    pub fn set_ordinary_pools(
        &mut self,
        pools: HashMap<String, OrdinaryPool>,
        fallback: Option<Card>,
    ) {
        self.ordinary_pools = pools;
        self.fallback = fallback;
    }

    pub fn restore_ordinary_history(&mut self, history: Vec<OrdinaryShown>) {
        let original = history.clone();
        self.ordinary_history.clear();
        for shown in history {
            if shown.shown_at_ms <= self.last_now_ms.saturating_sub(ORDINARY_HISTORY_MS) {
                continue;
            }
            if let Some(saved) = self.ordinary_history.iter_mut().find(|saved| {
                saved.channel_id == shown.channel_id && saved.item_id == shown.item_id
            }) {
                saved.shown_at_ms = saved.shown_at_ms.max(shown.shown_at_ms);
            } else {
                self.ordinary_history.push(shown);
            }
        }
        self.ordinary_history_changed = self.ordinary_history != original;
    }

    pub fn ordinary_history(&self) -> &[OrdinaryShown] {
        &self.ordinary_history
    }

    pub fn take_ordinary_history_changed(&mut self) -> bool {
        std::mem::take(&mut self.ordinary_history_changed)
    }

    pub fn pending_aircraft_ack(&self) -> Option<(&AircraftObservation, &Card)> {
        let active = self.active.as_ref()?;
        let event = active.event.as_ref()?;
        if !event.real || event.acknowledged || event.kind != InterruptKind::Aircraft {
            return None;
        }
        Some((event.aircraft.as_ref()?, &active.ordinary.card))
    }

    #[cfg(test)]
    fn has_pending_aircraft(&self, event_id: &str) -> bool {
        self.events.iter().any(|queued| {
            queued.real
                && queued.event.kind == InterruptKind::Aircraft
                && queued.event.event_id == event_id
        })
    }

    pub fn history(&self) -> &[Start] {
        &self.history
    }

    pub fn take_history_changed(&mut self) -> bool {
        std::mem::take(&mut self.history_changed)
    }

    /// Current and interrupted cards keep their snapshots until a safe boundary.
    pub fn set_catalog(&mut self, cards: Vec<Card>, today: String) {
        let cards = cards
            .into_iter()
            .filter(|card| valid_card(card, &today, self.last_now_ms))
            .collect::<Vec<_>>();
        if let Some(active) = self.active.as_mut().filter(|active| active.event.is_none()) {
            remap_cursor(&mut active.ordinary, &self.cards, &cards);
        }
        if let Some(saved) = self.saved.as_mut() {
            remap_cursor(saved, &self.cards, &cards);
        }
        if cards.is_empty() && self.fallback.is_none() {
            self.saved = None;
            self.events.clear();
        }
        self.cards = cards;
        self.today = today;
    }

    /// Polls refresh queued snapshots without moving their arrival order.
    pub fn set_events(&mut self, events: Vec<Interrupt>) {
        if self.paused {
            self.events.clear();
            return;
        }
        self.prune_events(self.last_now_ms);
        for event in events {
            if !self.pending_eligible(&event, true, self.last_now_ms) {
                continue;
            }
            if let Some(queued) = self.events.iter_mut().find(|queued| {
                queued.real
                    && queued.event.kind == event.kind
                    && queued.event.event_id == event.event_id
            }) {
                queued.event = event;
            } else if self.events.len() < MAX_PENDING_EVENTS {
                self.events.push(QueuedEvent { event, real: true });
            }
        }
    }

    pub fn set_interrupt_enabled(&mut self, kind: InterruptKind, enabled: bool, now_ms: i64) {
        self.last_now_ms = now_ms;
        match kind {
            InterruptKind::Aircraft => self.aircraft_enabled = enabled,
            InterruptKind::Space => self.space_enabled = enabled,
        }
        if !enabled {
            self.events
                .retain(|queued| !queued.real || queued.event.kind != kind);
            if self.active.as_ref().is_some_and(|active| {
                active.shown_at_ms.is_some()
                    && active
                        .event
                        .as_ref()
                        .is_some_and(|event| event.real && event.kind == kind)
            }) {
                self.restore_ordinary(now_ms);
            }
        }
    }

    /// Returns true only for a matching, timely first ACK. An unseen request
    /// consumes no quota, including when its transition times out.
    pub fn acknowledge(&mut self, sequence: u64, now_ms: i64) -> bool {
        self.last_now_ms = now_ms;
        if self.presentation.as_ref().map(|frame| frame.sequence) != Some(sequence) {
            return false;
        }
        let Some(active) = self.active.as_ref() else {
            return false;
        };
        if active.shown_at_ms.is_some()
            || (active.event.is_none()
                && (card_expired(&active.ordinary.card, now_ms)
                    || !self.pool_contains(&active.ordinary.card, now_ms)))
            || now_ms.saturating_sub(active.transition_at_ms) >= self.policy.transition_timeout_ms
        {
            return false;
        }
        let active = self.active.as_mut().unwrap();
        active.shown_at_ms = Some(now_ms);
        let shown = if active.event.is_none() && !active.ordinary.visit_recorded {
            active.ordinary.visit_recorded = true;
            self.ordinary_pools
                .contains_key(&active.ordinary.card.channel_id)
                .then(|| OrdinaryShown {
                    channel_id: active.ordinary.card.channel_id.clone(),
                    item_id: active.ordinary.card.item_id.clone(),
                    shown_at_ms: now_ms,
                })
        } else {
            None
        };
        if active.protect_after_ack {
            self.protected_until_ms = now_ms.saturating_add(self.policy.recovery_ms);
            active.protect_after_ack = false;
            if self.paused {
                self.paused_at_ms = now_ms;
            }
        }
        if let Some(event) = active
            .event
            .as_mut()
            .filter(|event| event.real && !event.acknowledged)
        {
            self.history.push(Start {
                kind: event.kind,
                event_id: event.id.clone(),
                started_at_ms: now_ms,
            });
            event.acknowledged = true;
            self.history_changed = true;
        }
        if let Some(shown) = shown {
            self.record_ordinary(shown);
        }
        true
    }

    pub fn pause(&mut self, now_ms: i64) {
        self.last_now_ms = now_ms;
        self.events.clear();
        if !self.paused {
            if let Some(active) = self.active.as_mut() {
                if let Some(shown_at) = active.shown_at_ms {
                    active.remaining_ms = active
                        .remaining_ms
                        .saturating_sub(now_ms.saturating_sub(shown_at).max(0))
                        .max(0);
                    active.shown_at_ms = Some(now_ms);
                }
            }
            self.paused = true;
            self.paused_at_ms = now_ms;
        }
        if self
            .active
            .as_ref()
            .is_some_and(|active| active.event.is_some() && active.shown_at_ms.is_none())
        {
            // A pending interrupt is unseen; reject its eventual ACK by restoring a new sequence.
            self.restore_ordinary(now_ms);
        }
    }

    pub fn resume(&mut self, now_ms: i64) {
        self.last_now_ms = now_ms;
        if self.paused {
            if self.protected_until_ms > self.paused_at_ms {
                self.protected_until_ms = self
                    .protected_until_ms
                    .saturating_add(now_ms.saturating_sub(self.paused_at_ms).max(0));
            }
            if let Some(active) = self.active.as_mut() {
                if active.shown_at_ms.is_some() {
                    active.shown_at_ms = Some(now_ms);
                }
            }
            self.paused = false;
        }
    }

    pub fn next(&mut self, now_ms: i64) {
        self.last_now_ms = now_ms;
        self.advance(now_ms);
    }

    pub fn previous(&mut self, now_ms: i64) {
        self.last_now_ms = now_ms;
        let next_index = if let Some(active) = self.active.take() {
            if active.event.is_some() {
                self.restore_ordinary(now_ms);
                return;
            }
            let mut ordinary = active.ordinary;
            match self
                .cards
                .iter()
                .position(|card| card.channel_id == ordinary.card.channel_id)
            {
                Some(index)
                    if !valid_card(&ordinary.card, &self.today, now_ms)
                        || !self.pool_contains(&ordinary.card, now_ms) =>
                {
                    index + 1
                }
                Some(index) if ordinary.part > 0 => {
                    ordinary.part -= 1;
                    ordinary.cursor = index;
                    self.publish(ordinary, None, false, now_ms);
                    return;
                }
                Some(index) => index,
                None => ordinary.cursor,
            }
        } else {
            0
        };
        if self.cards.is_empty() {
            self.show_index(0, false, now_ms);
            return;
        }
        let next_index = next_index % self.cards.len();
        let selected = (0..self.cards.len()).find_map(|offset| {
            let cursor = (next_index + self.cards.len() - 1 - offset) % self.cards.len();
            self.select_card(cursor, now_ms).map(|card| (cursor, card))
        });
        let Some((cursor, card)) = selected else {
            self.show_index(0, false, now_ms);
            return;
        };
        let part = card.parts.len() - 1;
        self.publish(
            Ordinary {
                card,
                part,
                cursor,
                visit_recorded: false,
                fallback: false,
            },
            None,
            false,
            now_ms,
        );
    }

    /// Sleep/reconnect begins a fresh ordinary rotation and discards transient
    /// candidates, while pause and durable quota and identity history remain intact.
    pub fn reconnect(&mut self, now_ms: i64) {
        self.last_now_ms = now_ms;
        self.events.clear();
        self.saved = None;
        self.paused_at_ms = now_ms;
        self.protected_until_ms = i64::MIN;
        self.prune_history(now_ms);
        self.show_index(0, false, now_ms);
    }

    /// Control-only interrupts use the same FIFO without consuming real-event quota.
    pub fn test_interrupt(&mut self, kind: InterruptKind, card: Card, now_ms: i64) -> bool {
        self.last_now_ms = now_ms;
        self.prune_events(now_ms);
        if self.paused
            || !valid_card(&card, &self.today, now_ms)
            || !self.has_ordinary_catalog()
            || self.active.is_none()
            || self.events.len() >= MAX_PENDING_EVENTS
        {
            return false;
        }
        self.events.push(QueuedEvent {
            event: Interrupt {
                aircraft: None,
                kind,
                event_id: format!("test-{}", self.sequence),
                valid_until_ms: i64::MAX,
                score: 0,
                event_at_ms: now_ms,
                card,
            },
            real: false,
        });
        if self.events.len() == 1
            && self.can_start_interrupt()
            && self.active.as_ref().unwrap().shown_at_ms.is_some()
        {
            let queued = self.events.remove(0);
            self.begin_interrupt(queued.event, queued.real, now_ms);
        }
        true
    }

    /// Returns whether a new presentation (or an empty board) must be sent.
    pub fn tick(&mut self, now_ms: i64) -> bool {
        self.last_now_ms = now_ms;
        let previous = self.presentation.as_ref().map(|frame| frame.sequence);
        self.prune_history(now_ms);
        self.prune_events(now_ms);
        if self.active.as_ref().is_some_and(|active| {
            active.event.is_none()
                && (card_expired(&active.ordinary.card, now_ms)
                    || !self.pool_contains(&active.ordinary.card, now_ms))
        }) {
            self.advance(now_ms);
        } else if self.active.is_none() {
            self.show_index(0, false, now_ms);
        } else if self.active.as_ref().unwrap().shown_at_ms.is_none() {
            let active = self.active.as_ref().unwrap();
            if now_ms.saturating_sub(active.transition_at_ms) >= self.policy.transition_timeout_ms {
                if active.event.is_some() {
                    self.restore_ordinary(now_ms);
                } else if !self.ordinary_eligible(&active.ordinary) {
                    self.advance(now_ms);
                } else {
                    let active = self.active.take().unwrap();
                    self.publish(active.ordinary, None, active.protect_after_ack, now_ms);
                }
            }
        } else if !self.has_ordinary_catalog() {
            self.show_index(0, false, now_ms);
        } else if self.active.as_ref().is_some_and(|active| {
            active.event.is_none() && !self.ordinary_eligible(&active.ordinary)
        }) {
            self.advance(now_ms);
        } else if self
            .active
            .as_ref()
            .and_then(|active| active.event.as_ref())
            .is_some_and(|event| event.real && !self.enabled(event.kind))
        {
            self.restore_ordinary(now_ms);
        } else if !self.paused {
            let finished = self.active.as_ref().is_some_and(|active| {
                now_ms.saturating_sub(active.shown_at_ms.unwrap()) >= active.remaining_ms
            });
            let can_start = if self.can_start_interrupt() {
                !finished && now_ms >= self.protected_until_ms
            } else {
                finished
                    && self.active.as_ref().is_some_and(|active| {
                        active.ordinary.part + 1 == active.ordinary.card.parts.len()
                    })
            };
            if can_start
                && self.events.first().is_some_and(|queued| {
                    !queued.real || self.within_budget(queued.event.kind, now_ms)
                })
            {
                let queued = self.events.remove(0);
                self.begin_interrupt(queued.event, queued.real, now_ms);
            } else if finished {
                self.finish_part(now_ms);
            }
        }
        previous != self.presentation.as_ref().map(|frame| frame.sequence)
    }

    fn enabled(&self, kind: InterruptKind) -> bool {
        match kind {
            InterruptKind::Aircraft => self.aircraft_enabled,
            InterruptKind::Space => self.space_enabled,
        }
    }

    fn can_start_interrupt(&self) -> bool {
        self.active
            .as_ref()
            .and_then(|active| active.event.as_ref())
            .is_none()
    }

    fn pending_eligible(&self, event: &Interrupt, real: bool, now_ms: i64) -> bool {
        if !self.has_ordinary_catalog()
            || (real && !self.enabled(event.kind))
            || event.valid_until_ms <= now_ms
            || !valid_card(&event.card, &self.today, now_ms)
            || (real
                && self.active.as_ref().is_some_and(|active| {
                    active.event.as_ref().is_some_and(|active| {
                        active.real && active.kind == event.kind && active.id == event.event_id
                    })
                }))
        {
            return false;
        }
        !real
            || !self.history.iter().any(|start| {
                start.kind == event.kind
                    && start.event_id == event.event_id
                    && (event.kind == InterruptKind::Space
                        || start.started_at_ms
                            > now_ms.saturating_sub(self.policy.aircraft_dedup_ms))
            })
    }

    fn prune_events(&mut self, now_ms: i64) {
        let mut events = std::mem::take(&mut self.events);
        events.retain(|queued| self.pending_eligible(&queued.event, queued.real, now_ms));
        self.events = events;
    }

    fn within_hourly_limits(&self, kind: InterruptKind, now_ms: i64) -> bool {
        let (recent, recent_aircraft) = self
            .history
            .iter()
            .filter(|start| start.started_at_ms > now_ms.saturating_sub(HOUR_MS))
            .fold((0, 0), |(all, aircraft), start| {
                (
                    all + 1,
                    aircraft + usize::from(start.kind == InterruptKind::Aircraft),
                )
            });
        recent < self.policy.combined_limit
            && (kind != InterruptKind::Aircraft || recent_aircraft < self.policy.aircraft_limit)
    }

    fn within_budget(&self, kind: InterruptKind, now_ms: i64) -> bool {
        self.within_hourly_limits(kind, now_ms)
            && (kind != InterruptKind::Aircraft
                || !self.history.iter().any(|start| {
                    start.kind == InterruptKind::Aircraft
                        && start.started_at_ms
                            > now_ms.saturating_sub(self.policy.aircraft_cooldown_ms)
                }))
    }

    fn has_ordinary_catalog(&self) -> bool {
        !self.cards.is_empty() || self.fallback.is_some()
    }

    fn pool_contains(&self, card: &Card, now_ms: i64) -> bool {
        self.ordinary_pools
            .get(&card.channel_id)
            .is_none_or(|pool| {
                pool.candidates.iter().any(|candidate| {
                    candidate.channel_id == card.channel_id
                        && candidate.item_id == card.item_id
                        && valid_card(candidate, &self.today, now_ms)
                })
            })
    }

    fn last_ordinary_shown(&self, card: &Card) -> Option<i64> {
        self.ordinary_history
            .iter()
            .find(|shown| shown.channel_id == card.channel_id && shown.item_id == card.item_id)
            .map(|shown| shown.shown_at_ms)
    }

    fn select_card(&self, cursor: usize, now_ms: i64) -> Option<Card> {
        let card = &self.cards[cursor];
        let Some(pool) = self.ordinary_pools.get(&card.channel_id) else {
            return valid_card(card, &self.today, now_ms).then(|| card.clone());
        };
        pool.candidates
            .iter()
            .enumerate()
            .filter(|(_, candidate)| {
                candidate.channel_id == card.channel_id
                    && valid_card(candidate, &self.today, now_ms)
            })
            .filter(|(_, candidate)| {
                pool.min_repeat_ms <= 0
                    || self
                        .last_ordinary_shown(candidate)
                        .is_none_or(|shown| now_ms.saturating_sub(shown) >= pool.min_repeat_ms)
            })
            .min_by_key(|(index, candidate)| {
                (
                    self.last_ordinary_shown(candidate).unwrap_or(i64::MIN),
                    *index,
                )
            })
            .map(|(_, card)| card.clone())
    }

    fn ordinary_eligible(&self, ordinary: &Ordinary) -> bool {
        if !valid_card(&ordinary.card, &self.today, self.last_now_ms) {
            return false;
        }
        if ordinary.fallback {
            return self
                .fallback
                .as_ref()
                .is_some_and(|card| valid_card(card, &self.today, self.last_now_ms))
                && !(0..self.cards.len())
                    .any(|cursor| self.select_card(cursor, self.last_now_ms).is_some());
        }
        self.pool_contains(&ordinary.card, self.last_now_ms)
            && self
                .cards
                .iter()
                .any(|card| card.channel_id == ordinary.card.channel_id)
    }

    fn begin_interrupt(&mut self, event: Interrupt, real: bool, now_ms: i64) {
        if let Some(active) = self.active.take() {
            if active.event.is_none() {
                self.saved = Some(active.ordinary);
            }
        }
        self.publish(
            Ordinary {
                card: event.card,
                part: 0,
                cursor: 0,
                visit_recorded: false,
                fallback: false,
            },
            Some(Event {
                kind: event.kind,
                id: event.event_id,
                real,
                acknowledged: false,
                aircraft: event.aircraft,
            }),
            false,
            now_ms,
        );
    }

    fn finish_part(&mut self, now_ms: i64) {
        if self.active.as_ref().is_some_and(|active| {
            active.event.is_some() && active.ordinary.part + 1 < active.ordinary.card.parts.len()
        }) {
            let mut active = self.active.take().unwrap();
            active.ordinary.part += 1;
            self.publish(active.ordinary, active.event, false, now_ms);
        } else {
            self.advance(now_ms);
        }
    }

    fn advance(&mut self, now_ms: i64) {
        let Some(active) = self.active.take() else {
            self.show_index(0, false, now_ms);
            return;
        };
        if active.event.is_some() {
            self.restore_ordinary(now_ms);
            return;
        }
        let mut ordinary = active.ordinary;
        match self
            .cards
            .iter()
            .position(|card| card.channel_id == ordinary.card.channel_id)
        {
            Some(index)
                if !valid_card(&ordinary.card, &self.today, now_ms)
                    || !self.pool_contains(&ordinary.card, now_ms) =>
            {
                self.show_index(index, false, now_ms);
            }
            Some(index) if ordinary.part + 1 < ordinary.card.parts.len() => {
                ordinary.part += 1;
                ordinary.cursor = index;
                self.publish(ordinary, None, false, now_ms);
            }
            Some(index) => self.show_index(index + 1, false, now_ms),
            None => self.show_index(ordinary.cursor, false, now_ms),
        }
    }

    fn restore_ordinary(&mut self, now_ms: i64) {
        if let Some(mut saved) = self.saved.take() {
            if let Some(index) = self
                .cards
                .iter()
                .position(|card| card.channel_id == saved.card.channel_id)
            {
                if valid_card(&saved.card, &self.today, now_ms)
                    && self.pool_contains(&saved.card, now_ms)
                {
                    saved.cursor = index;
                    self.publish(saved, None, true, now_ms);
                } else {
                    self.show_index(index, true, now_ms);
                }
            } else {
                self.show_index(saved.cursor, true, now_ms);
            }
        } else {
            self.show_index(0, true, now_ms);
        }
    }

    fn show_index(&mut self, index: usize, protect: bool, now_ms: i64) {
        let ordinary = (0..self.cards.len())
            .find_map(|offset| {
                let cursor = (index + offset) % self.cards.len();
                self.select_card(cursor, now_ms).map(|card| Ordinary {
                    card,
                    part: 0,
                    cursor,
                    visit_recorded: false,
                    fallback: false,
                })
            })
            .or_else(|| {
                self.fallback
                    .as_ref()
                    .filter(|card| valid_card(card, &self.today, now_ms))
                    .map(|card| Ordinary {
                        card: card.clone(),
                        part: 0,
                        cursor: 0,
                        visit_recorded: false,
                        fallback: true,
                    })
            });
        let Some(ordinary) = ordinary else {
            self.active = None;
            self.presentation = None;
            self.protected_until_ms = i64::MIN;
            return;
        };
        self.publish(ordinary, None, protect, now_ms);
    }

    fn publish(&mut self, ordinary: Ordinary, event: Option<Event>, protect: bool, now_ms: i64) {
        self.sequence += 1;
        self.presentation = Some(Presentation {
            sequence: self.sequence,
            channel_id: ordinary.card.channel_id.clone(),
            item_id: ordinary.card.item_id.clone(),
            part: ordinary.part,
            parts: ordinary.card.parts.len(),
            dwell_ms: ordinary.card.dwell_ms,
            message: ordinary.card.parts[ordinary.part].clone(),
            kind: match event.as_ref().map(|event| event.kind) {
                None => "ordinary",
                Some(InterruptKind::Aircraft) => "aircraft",
                Some(InterruptKind::Space) => "space",
            }
            .into(),
        });
        self.active = Some(Active {
            remaining_ms: ordinary.card.dwell_ms as i64,
            ordinary,
            event,
            transition_at_ms: now_ms,
            shown_at_ms: None,
            protect_after_ack: protect,
        });
    }

    fn prune_history(&mut self, now_ms: i64) {
        let ordinary_before = self.ordinary_history.len();
        self.ordinary_history
            .retain(|shown| shown.shown_at_ms > now_ms.saturating_sub(ORDINARY_HISTORY_MS));
        self.ordinary_history_changed |= self.ordinary_history.len() != ordinary_before;
        let before = self.history.len();
        let oldest = now_ms.saturating_sub(
            self.policy
                .aircraft_dedup_ms
                .max(self.policy.aircraft_cooldown_ms),
        );
        // Space identities remain durable to preserve once-per-pass behavior across restarts.
        self.history
            .retain(|start| start.kind == InterruptKind::Space || start.started_at_ms > oldest);
        self.history_changed |= self.history.len() != before;
    }

    fn record_ordinary(&mut self, shown: OrdinaryShown) {
        if let Some(saved) = self
            .ordinary_history
            .iter_mut()
            .find(|saved| saved.channel_id == shown.channel_id && saved.item_id == shown.item_id)
        {
            if shown.shown_at_ms > saved.shown_at_ms {
                saved.shown_at_ms = shown.shown_at_ms;
                self.ordinary_history_changed = true;
            }
        } else {
            self.ordinary_history.push(shown);
            self.ordinary_history_changed = true;
        }
    }
}

fn remap_cursor(ordinary: &mut Ordinary, previous: &[Card], current: &[Card]) {
    if let Some(index) = current
        .iter()
        .position(|card| card.channel_id == ordinary.card.channel_id)
    {
        ordinary.cursor = index;
    } else if !previous.is_empty() {
        let next = previous
            .iter()
            .position(|card| card.channel_id == ordinary.card.channel_id)
            .map_or(ordinary.cursor, |index| index + 1);
        for offset in 0..previous.len() {
            let successor = &previous[(next + offset) % previous.len()].channel_id;
            if let Some(index) = current
                .iter()
                .position(|card| card.channel_id == *successor)
            {
                ordinary.cursor = index;
                return;
            }
        }
        ordinary.cursor = 0;
    }
}

fn card_expired(card: &Card, now_ms: i64) -> bool {
    card.valid_until_ms.is_some_and(|until| until <= now_ms)
}

fn valid_card(card: &Card, today: &str, now_ms: i64) -> bool {
    !card.parts.is_empty()
        && card.dwell_ms > 0
        && card.dwell_ms <= i64::MAX as u64
        && card.valid_on.as_deref().is_none_or(|date| date == today)
        && !card_expired(card, now_ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Message;

    fn card(id: &str) -> Card {
        Card {
            channel_id: id.into(),
            item_id: format!("{id}-item"),
            parts: vec![Message {
                id: id.into(),
                lines: vec![id.into()],
                cells: vec![],
            }],
            dwell_ms: 45_000,
            valid_on: None,
            valid_until_ms: None,
        }
    }

    fn scheduler() -> Scheduler {
        Scheduler::new(vec![card("a"), card("b")], "2026-10-12".into(), vec![], 0)
    }

    fn multipart(id: &str, parts: usize) -> Card {
        let mut result = card(id);
        for part in 1..parts {
            result.parts.push(Message {
                id: format!("{id}:{part}"),
                lines: vec![format!("{id} part {part}")],
                cells: vec![],
            });
        }
        result
    }

    fn candidate(channel: &str, item: &str, parts: usize) -> Card {
        let mut result = multipart(channel, parts);
        result.item_id = item.into();
        result
    }

    fn pooled(candidates: Vec<Card>, min_repeat_ms: i64, others: Vec<Card>) -> Scheduler {
        let mut scheduler = Scheduler::new(vec![], "2026-10-12".into(), vec![], 0);
        replace_pool(&mut scheduler, candidates, min_repeat_ms, others);
        scheduler.reconnect(0);
        scheduler
    }

    fn replace_pool(
        scheduler: &mut Scheduler,
        candidates: Vec<Card>,
        min_repeat_ms: i64,
        others: Vec<Card>,
    ) {
        let first = candidates[0].clone();
        scheduler.set_ordinary_pools(
            HashMap::from([(
                first.channel_id.clone(),
                OrdinaryPool {
                    candidates,
                    min_repeat_ms,
                },
            )]),
            Some(card("fallback")),
        );
        scheduler.set_catalog(
            std::iter::once(first).chain(others).collect(),
            "2026-10-12".into(),
        );
    }

    #[test]
    fn ordinary_expiry_replaces_a_paused_snapshot_even_when_its_channel_still_has_content() {
        let mut old = candidate("alerts", "old", 2);
        old.valid_until_ms = Some(1_000);
        let mut current = candidate("alerts", "current", 2);
        current.valid_until_ms = Some(10_000);
        let mut scheduler =
            Scheduler::new(vec![old, card("other")], "2026-10-12".into(), vec![], 0);
        ack(&mut scheduler, 0);
        scheduler.set_catalog(vec![current, card("other")], "2026-10-12".into());
        scheduler.pause(100);
        assert!(!scheduler.tick(999));
        assert!(scheduler.tick(1_000));
        assert_eq!(scheduler.presentation().unwrap().item_id, "current");
        assert_eq!(scheduler.presentation().unwrap().part, 0);
        assert!(scheduler.is_paused());
        ack(&mut scheduler, 1_000);
        assert!(scheduler.tick(10_000));
        assert_eq!(scheduler.presentation().unwrap().channel_id, "other");
    }

    #[test]
    fn expiry_during_transition_rejects_the_old_ack_and_reselects_without_waiting_for_the_watchdog()
    {
        for paused in [false, true] {
            let mut old = candidate("alerts", "old", 2);
            old.valid_until_ms = Some(1_000);
            let mut scheduler = Scheduler::new(vec![old], "2026-10-12".into(), vec![], 0);
            let old_sequence = scheduler.presentation().unwrap().sequence;
            scheduler.set_catalog(vec![candidate("alerts", "current", 2)], "2026-10-12".into());
            if paused {
                scheduler.pause(100);
            }
            assert!(!scheduler.acknowledge(old_sequence, 1_000));
            assert!(scheduler.tick(1_000));
            assert_eq!(scheduler.presentation().unwrap().item_id, "current");
            assert!(!scheduler.acknowledge(old_sequence, 1_001));
            ack(&mut scheduler, 1_001);
            assert_eq!(scheduler.is_paused(), paused);
        }
    }

    #[test]
    fn expired_remaining_parts_cannot_return_through_navigation_or_interrupt_restoration() {
        for navigate in [
            Scheduler::next as fn(&mut Scheduler, i64),
            Scheduler::previous,
        ] {
            let mut old = candidate("alerts", "old", 2);
            old.valid_until_ms = Some(1_000);
            let mut scheduler = Scheduler::new(vec![old.clone()], "2026-10-12".into(), vec![], 0);
            ack(&mut scheduler, 0);
            scheduler.set_catalog(vec![candidate("alerts", "current", 2)], "2026-10-12".into());
            navigate(&mut scheduler, 1_000);
            assert_eq!(scheduler.presentation().unwrap().item_id, "current");

            let mut scheduler = Scheduler::new(vec![old], "2026-10-12".into(), vec![], 0);
            ack(&mut scheduler, 0);
            scheduler.next(100);
            ack(&mut scheduler, 100);
            admit(&mut scheduler, InterruptKind::Aircraft, "plane", 200);
            scheduler.set_catalog(vec![candidate("alerts", "current", 2)], "2026-10-12".into());
            navigate(&mut scheduler, 1_000);
            assert_eq!(scheduler.presentation().unwrap().item_id, "current");
            assert_eq!(scheduler.presentation().unwrap().part, 0);
        }
    }

    #[test]
    fn catalog_selection_skips_expired_cards_in_both_directions_without_recomposition() {
        let mut expired = card("expired");
        expired.valid_until_ms = Some(0);
        let mut brief = card("brief");
        brief.valid_until_ms = Some(1_000);
        let mut scheduler = Scheduler::new(
            vec![expired, card("a"), brief.clone(), card("c")],
            "2026-10-12".into(),
            vec![],
            0,
        );
        assert_eq!(scheduler.presentation().unwrap().channel_id, "a");
        scheduler.next(1_000);
        assert_eq!(scheduler.presentation().unwrap().channel_id, "c");
        scheduler.previous(1_001);
        assert_eq!(scheduler.presentation().unwrap().channel_id, "a");
        scheduler.set_catalog(vec![brief], "2026-10-12".into());
        scheduler.next(1_002);
        assert!(scheduler.presentation().is_none());
    }

    #[test]
    fn ordinary_pools_rotate_one_item_per_visit_in_configured_channel_order() {
        let mut scheduler = pooled(
            vec![candidate("alerts", "a", 1), candidate("alerts", "b", 1)],
            0,
            vec![card("weather")],
        );
        assert_eq!(scheduler.presentation().unwrap().item_id, "a");
        ack(&mut scheduler, 0);
        scheduler.next(100);
        assert_eq!(scheduler.presentation().unwrap().channel_id, "weather");
        ack(&mut scheduler, 100);
        scheduler.next(200);
        assert_eq!(scheduler.presentation().unwrap().item_id, "b");
        ack(&mut scheduler, 200);
        scheduler.next(300);
        ack(&mut scheduler, 300);
        scheduler.next(400);
        assert_eq!(scheduler.presentation().unwrap().item_id, "a");
        ack(&mut scheduler, 400);
        assert_eq!(scheduler.ordinary_history().len(), 2);
        assert_eq!(
            scheduler
                .ordinary_history()
                .iter()
                .find(|shown| shown.item_id == "a")
                .unwrap()
                .shown_at_ms,
            400
        );
    }

    #[test]
    fn quake_cooldown_survives_restart_and_source_revision_and_uses_fallback_until_eligible() {
        let mut scheduler = pooled(vec![candidate("quakes", "event", 1)], 2 * HOUR_MS, vec![]);
        ack(&mut scheduler, 10);
        let saved = serde_json::to_string(scheduler.ordinary_history()).unwrap();
        scheduler.next(20);
        assert_eq!(scheduler.presentation().unwrap().channel_id, "fallback");
        assert!(scheduler.can_poll_aircraft());
        let mut revision = candidate("quakes", "event", 1);
        revision.parts[0].lines = vec!["UPDATED MAGNITUDE".into()];
        let mut restored = Scheduler::new(vec![], "2026-10-12".into(), vec![], 20);
        restored.restore_ordinary_history(serde_json::from_str(&saved).unwrap());
        replace_pool(&mut restored, vec![revision], 2 * HOUR_MS, vec![]);
        restored.reconnect(20);
        assert_eq!(restored.presentation().unwrap().channel_id, "fallback");
        ack(&mut restored, 20);
        restored.next(2 * HOUR_MS + 9);
        assert_eq!(restored.presentation().unwrap().channel_id, "fallback");
        ack(&mut restored, 2 * HOUR_MS + 9);
        assert!(restored.tick(2 * HOUR_MS + 10));
        assert_eq!(restored.presentation().unwrap().item_id, "event");
        assert_eq!(
            restored.presentation().unwrap().message.lines,
            vec!["UPDATED MAGNITUDE"]
        );
        ack(&mut restored, 2 * HOUR_MS + 10);
        assert_eq!(restored.ordinary_history().len(), 1);
    }

    #[test]
    fn ordinary_visit_history_records_only_the_first_ack_and_never_blocks_current_or_restored_parts(
    ) {
        let mut scheduler = pooled(vec![candidate("quakes", "event", 2)], 2 * HOUR_MS, vec![]);
        ack(&mut scheduler, 100);
        assert!(scheduler.take_ordinary_history_changed());
        assert!(!scheduler.acknowledge(scheduler.presentation().unwrap().sequence, 101));
        assert!(
            !scheduler.tick(150),
            "the new cooldown must not invalidate the active visit"
        );
        scheduler.next(200);
        assert_eq!(scheduler.presentation().unwrap().part, 1);
        ack(&mut scheduler, 200);
        admit(&mut scheduler, InterruptKind::Aircraft, "plane", 300);
        scheduler.next(400);
        assert_eq!(scheduler.presentation().unwrap().item_id, "event");
        assert_eq!(scheduler.presentation().unwrap().part, 1);
        ack(&mut scheduler, 400);
        assert_eq!(scheduler.ordinary_history()[0].shown_at_ms, 100);
        assert!(!scheduler.take_ordinary_history_changed());
        scheduler.next(500);
        assert_eq!(scheduler.presentation().unwrap().channel_id, "fallback");
    }

    #[test]
    fn removing_a_pool_item_cancels_its_active_or_saved_snapshot_without_removing_the_channel() {
        for state in ["transition", "paused", "interrupt"] {
            let mut scheduler = pooled(
                vec![candidate("alerts", "a", 2), candidate("alerts", "b", 1)],
                0,
                vec![],
            );
            let old_sequence = scheduler.presentation().unwrap().sequence;
            if state != "transition" {
                ack(&mut scheduler, 100);
            }
            if state == "paused" {
                scheduler.pause(150);
            }
            if state == "interrupt" {
                admit(&mut scheduler, InterruptKind::Aircraft, "plane", 150);
            }
            replace_pool(&mut scheduler, vec![candidate("alerts", "b", 1)], 0, vec![]);
            if state == "transition" {
                assert!(!scheduler.acknowledge(old_sequence, 200));
            }
            if state == "interrupt" {
                scheduler.next(200);
            } else {
                assert!(scheduler.tick(200));
            }
            assert_eq!(scheduler.presentation().unwrap().item_id, "b");
            ack(&mut scheduler, 200);
            assert_eq!(
                scheduler
                    .ordinary_history()
                    .iter()
                    .find(|shown| shown.item_id == "a")
                    .map(|shown| shown.shown_at_ms),
                (state != "transition").then_some(100)
            );
            assert_eq!(scheduler.is_paused(), state == "paused");
        }
    }

    #[test]
    fn ordinary_history_prunes_at_seven_days_and_upserts_duplicate_restore_entries() {
        let now = ORDINARY_HISTORY_MS + 100;
        let mut scheduler = Scheduler::new(vec![], "2026-10-12".into(), vec![], now);
        scheduler.restore_ordinary_history(vec![
            OrdinaryShown {
                channel_id: "alerts".into(),
                item_id: "old".into(),
                shown_at_ms: 100,
            },
            OrdinaryShown {
                channel_id: "alerts".into(),
                item_id: "same".into(),
                shown_at_ms: 101,
            },
            OrdinaryShown {
                channel_id: "alerts".into(),
                item_id: "same".into(),
                shown_at_ms: 102,
            },
        ]);
        assert_eq!(scheduler.ordinary_history().len(), 1);
        assert_eq!(scheduler.ordinary_history()[0].shown_at_ms, 102);
        assert!(scheduler.take_ordinary_history_changed());
        assert!(!scheduler.take_ordinary_history_changed());
        scheduler.tick(now + 2);
        assert!(scheduler.ordinary_history().is_empty());
        assert!(scheduler.take_ordinary_history_changed());
    }

    fn ack(scheduler: &mut Scheduler, now: i64) {
        assert!(scheduler.acknowledge(scheduler.presentation().unwrap().sequence, now));
    }

    fn event(kind: InterruptKind, id: &str, now: i64) -> Interrupt {
        Interrupt {
            aircraft: None,
            kind,
            event_id: id.into(),
            valid_until_ms: now + 120_000,
            event_at_ms: now,
            score: 1,
            card: card(id),
        }
    }

    fn admit(scheduler: &mut Scheduler, kind: InterruptKind, id: &str, now: i64) {
        scheduler.set_events(vec![event(kind, id, now)]);
        assert!(scheduler.tick(now));
        assert_eq!(scheduler.presentation().unwrap().channel_id, id);
        ack(scheduler, now);
    }

    #[test]
    fn ordered_parts_receive_full_dwell_only_after_matching_ack() {
        let mut a = card("a");
        a.parts.push(Message {
            id: "a2".into(),
            lines: vec!["second".into()],
            cells: vec![],
        });
        let mut s = Scheduler::new(vec![a, card("b")], "2026-10-12".into(), vec![], 0);
        assert_eq!(s.presentation().unwrap().sequence, 1);
        assert!(!s.acknowledge(42, 100));
        assert!(!s.tick(500));
        ack(&mut s, 1_000);
        assert!(!s.acknowledge(1, 1_200));
        assert!(!s.tick(45_999));
        assert!(s.tick(46_000));
        assert_eq!(s.presentation().unwrap().part, 1);
        ack(&mut s, 46_500);
        assert!(!s.tick(91_499));
        assert!(s.tick(91_500));
        assert_eq!(s.presentation().unwrap().channel_id, "b");
        s.next(91_501);
        assert_eq!(s.presentation().unwrap().channel_id, "a");
    }

    #[test]
    fn maximum_animation_duration_has_ack_delivery_grace() {
        let mut s = scheduler();
        assert!(s.acknowledge(1, 2_100));
        assert!(!s.tick(47_099));
        assert!(s.tick(47_100));
    }

    #[test]
    fn refresh_does_not_rewrite_current_or_interrupted_snapshot() {
        let mut s = scheduler();
        ack(&mut s, 0);
        let original = s.presentation().unwrap().message.clone();
        let mut updated = card("a");
        updated.item_id = "new-item".into();
        updated.parts[0].lines = vec!["new fact".into()];
        s.set_catalog(vec![updated, card("b")], "2026-10-12".into());
        assert_eq!(s.presentation().unwrap().message, original);
        admit(&mut s, InterruptKind::Aircraft, "plane", 3_000);
        assert_eq!(s.history().len(), 1);
        assert!(s.tick(48_000));
        assert_eq!(s.presentation().unwrap().message, original);
        ack(&mut s, 49_000);
        assert!(!s.tick(93_999));
        assert!(s.tick(94_000));
        assert_eq!(s.presentation().unwrap().channel_id, "b");
    }

    #[test]
    fn queued_space_waits_for_every_aircraft_part_then_restores_exact_ordinary_part() {
        let mut a = card("a");
        a.parts.push(Message {
            id: "second".into(),
            lines: vec!["second".into()],
            cells: vec![],
        });
        let mut s = Scheduler::new(vec![a, card("b")], "2026-10-12".into(), vec![], 0);
        s.next(0);
        ack(&mut s, 0);
        let mut plane = event(InterruptKind::Aircraft, "plane", 3_000);
        plane.card = multipart("plane", 2);
        s.set_events(vec![plane]);
        assert!(s.tick(3_000));
        s.set_events(vec![event(InterruptKind::Space, "iss-pass", 4_000)]);
        assert!(!s.tick(4_000));
        assert_eq!(s.presentation().unwrap().channel_id, "plane");
        ack(&mut s, 4_000);
        assert!(!s.tick(48_999));
        assert!(s.tick(49_000));
        assert_eq!(s.presentation().unwrap().channel_id, "plane");
        assert_eq!(s.presentation().unwrap().part, 1);
        ack(&mut s, 49_000);
        assert_eq!(s.history().len(), 1);
        assert!(!s.tick(93_999));
        assert!(s.tick(94_000));
        assert_eq!(s.presentation().unwrap().channel_id, "iss-pass");
        ack(&mut s, 94_000);
        assert_eq!(s.history().len(), 2);
        assert!(s.tick(139_000));
        assert_eq!(s.presentation().unwrap().channel_id, "a");
        assert_eq!(s.presentation().unwrap().part, 1);
        ack(&mut s, 139_000);
        assert!(s.tick(184_000));
        assert_eq!(s.presentation().unwrap().channel_id, "b");
    }

    #[test]
    fn transition_timeout_resends_ordinary_and_never_counts_unseen_interrupt() {
        let mut s = Scheduler::with_policy(
            vec![card("a"), card("b")],
            "2026-10-12".into(),
            vec![],
            0,
            Policy {
                transition_timeout_ms: 2_000,
                ..Policy::default()
            },
        );
        assert!(s.tick(2_000));
        assert_eq!(s.presentation().unwrap().sequence, 2);
        assert!(!s.acknowledge(1, 2_001));
        ack(&mut s, 2_001);
        s.set_events(vec![event(InterruptKind::Aircraft, "plane", 3_000)]);
        assert!(s.tick(3_000));
        let unseen = s.presentation().unwrap().sequence;
        assert!(!s.acknowledge(unseen, 5_000));
        assert!(s.tick(5_000));
        assert_eq!(s.presentation().unwrap().kind, "ordinary");
        assert!(s.history().is_empty());
        assert!(!s.acknowledge(unseen, 5_001));
    }

    #[test]
    fn interrupt_waits_for_transition_then_counts_once_on_ack() {
        let mut s = scheduler();
        s.set_events(vec![event(InterruptKind::Aircraft, "plane", 100)]);
        assert!(!s.tick(100));
        ack(&mut s, 1_000);
        assert!(s.tick(1_001));
        assert!(s.history().is_empty());
        ack(&mut s, 1_002);
        assert!(s.take_history_changed());
        assert!(!s.take_history_changed());
        assert!(!s.acknowledge(s.presentation().unwrap().sequence, 1_003));
        assert_eq!(s.history().len(), 1);
    }

    #[test]
    fn pause_preserves_remaining_dwell_and_suppresses_interrupts() {
        let mut s = scheduler();
        ack(&mut s, 0);
        s.pause(3_000);
        s.set_events(vec![event(InterruptKind::Aircraft, "plane", 4_000)]);
        assert!(!s.tick(100_000));
        assert!(s.is_paused());
        s.set_events(vec![]);
        s.resume(100_000);
        assert!(!s.tick(141_999));
        assert!(s.tick(142_000));
        assert_eq!(s.presentation().unwrap().channel_id, "b");
    }

    #[test]
    fn pause_before_ack_and_next_are_safe() {
        let mut s = scheduler();
        s.pause(50);
        ack(&mut s, 100);
        assert!(!s.tick(100_000));
        s.resume(100_000);
        assert!(!s.tick(144_999));
        s.pause(145_000);
        s.next(145_100);
        assert!(s.is_paused());
        assert_eq!(s.presentation().unwrap().channel_id, "b");
        ack(&mut s, 145_100);
        assert!(!s.tick(190_100));
        s.resume(200_000);
        assert!(!s.tick(244_999));
        assert!(s.tick(245_000));
    }

    #[test]
    fn previous_and_next_move_one_part_and_wrap_while_remaining_paused() {
        let mut s = Scheduler::new(
            vec![multipart("a", 2), multipart("b", 3), card("c")],
            "2026-10-12".into(),
            vec![],
            0,
        );
        ack(&mut s, 0);
        s.pause(100);
        let mut now = 200;
        for (channel, part) in [("c", 0), ("b", 2), ("b", 1), ("b", 0), ("a", 1), ("a", 0)] {
            s.previous(now);
            let frame = s.presentation().unwrap();
            assert_eq!((frame.channel_id.as_str(), frame.part), (channel, part));
            assert!(s.is_paused());
            ack(&mut s, now);
            now += 100;
        }
        for (channel, part) in [("a", 1), ("b", 0), ("b", 1), ("b", 2), ("c", 0), ("a", 0)] {
            s.next(now);
            let frame = s.presentation().unwrap();
            assert_eq!((frame.channel_id.as_str(), frame.part), (channel, part));
            assert!(s.is_paused());
            ack(&mut s, now);
            now += 100;
        }
        assert!(!s.tick(100_000));
        s.resume(100_000);
        assert!(!s.tick(144_999));
        assert!(s.tick(145_000));
        assert_eq!(s.presentation().unwrap().part, 1);

        let mut single = Scheduler::new(vec![multipart("only", 3)], "2026-10-12".into(), vec![], 0);
        let initial_sequence = single.presentation().unwrap().sequence;
        single.previous(100);
        assert_eq!(single.presentation().unwrap().part, 2);
        let previous_sequence = single.presentation().unwrap().sequence;
        single.next(200);
        assert_eq!(single.presentation().unwrap().part, 0);
        assert!(!single.acknowledge(initial_sequence, 200));
        assert!(!single.acknowledge(previous_sequence, 200));
        ack(&mut single, 200);
    }

    #[test]
    fn previous_preserves_snapshots_and_reselects_removed_or_expired_channels() {
        let mut s = Scheduler::new(
            vec![multipart("a", 2), multipart("b", 2), card("c")],
            "2026-10-12".into(),
            vec![],
            0,
        );
        s.next(0);
        let mut updated = multipart("a", 2);
        updated.parts[0].lines = vec!["replacement".into()];
        s.set_catalog(
            vec![updated, multipart("b", 2), card("c")],
            "2026-10-12".into(),
        );
        s.previous(100);
        assert_eq!(s.presentation().unwrap().message.lines, vec!["a"]);
        s.next(200);
        s.next(300);
        s.set_catalog(vec![card("a"), multipart("c", 2)], "2026-10-12".into());
        s.previous(400);
        assert_eq!(s.presentation().unwrap().channel_id, "a");

        let mut yesterday = multipart("a", 2);
        yesterday.valid_on = Some("2026-10-12".into());
        let mut s = Scheduler::new(vec![yesterday], "2026-10-12".into(), vec![], 0);
        let mut today = multipart("a", 3);
        today.item_id = "today".into();
        today.valid_on = Some("2026-10-13".into());
        s.set_catalog(vec![today], "2026-10-13".into());
        s.previous(100);
        assert_eq!(s.presentation().unwrap().item_id, "today");
        assert_eq!(s.presentation().unwrap().part, 2);
    }

    #[test]
    fn navigation_dismisses_interrupts_to_the_saved_part_without_replaying_them() {
        for navigate in [
            Scheduler::previous as fn(&mut Scheduler, i64),
            Scheduler::next,
        ] {
            for paused in [false, true] {
                let mut s = Scheduler::new(
                    vec![multipart("a", 2), card("b")],
                    "2026-10-12".into(),
                    vec![],
                    0,
                );
                s.next(0);
                ack(&mut s, 0);
                let original = s.presentation().unwrap().message.clone();
                admit(&mut s, InterruptKind::Aircraft, "plane", 3_000);
                if paused {
                    s.pause(4_000);
                }
                navigate(&mut s, 5_000);
                let restored = s.presentation().unwrap();
                assert_eq!(restored.kind, "ordinary");
                assert_eq!(restored.part, 1);
                assert_eq!(restored.message, original);
                assert_eq!(s.is_paused(), paused);
                assert_eq!(s.history().len(), 1);
                ack(&mut s, 5_000);
                s.previous(5_100);
                assert_eq!(s.presentation().unwrap().kind, "ordinary");
                assert_eq!(s.presentation().unwrap().part, 0);
                assert_eq!(s.history().len(), 1);
            }
        }
    }

    #[test]
    fn manual_navigation_rejects_late_acks_from_an_unseen_interrupt() {
        for navigate in [
            Scheduler::previous as fn(&mut Scheduler, i64),
            Scheduler::next,
        ] {
            let mut s = scheduler();
            ack(&mut s, 0);
            s.set_events(vec![event(InterruptKind::Aircraft, "plane", 100)]);
            assert!(s.tick(100));
            let unseen = s.presentation().unwrap().sequence;
            navigate(&mut s, 150);
            assert_eq!(s.presentation().unwrap().channel_id, "a");
            assert!(!s.acknowledge(unseen, 200));
            ack(&mut s, 200);
            assert!(s.history().is_empty());
            assert!(!s.tick(10_200));
        }
    }

    #[test]
    fn pause_discards_queued_and_incoming_events_and_blocks_test_interrupts() {
        for kind in [InterruptKind::Aircraft, InterruptKind::Space] {
            let mut s = scheduler();
            ack(&mut s, 0);
            s.set_events(vec![event(kind, "queued", 100)]);
            s.pause(100);
            assert!(s.events.is_empty());
            s.set_events(vec![event(kind, "incoming", 200)]);
            assert!(s.events.is_empty());
            assert!(!s.test_interrupt(kind, card("test"), 200));
            assert!(!s.tick(300));
            s.resume(400);
            assert!(!s.tick(400));
            assert!(s.history().is_empty());
            admit(&mut s, kind, "fresh", 500);
            assert_eq!(s.history().len(), 1);
        }
    }

    #[test]
    fn pausing_cancels_unseen_real_and_test_interrupts_without_consuming_quota() {
        for real in [false, true] {
            let mut s = scheduler();
            ack(&mut s, 0);
            if real {
                s.set_events(vec![event(InterruptKind::Aircraft, "plane", 100)]);
                assert!(s.tick(100));
            } else {
                assert!(s.test_interrupt(InterruptKind::Aircraft, card("test"), 100));
            }
            let unseen = s.presentation().unwrap().sequence;
            s.pause(150);
            assert!(s.is_paused());
            assert_eq!(s.presentation().unwrap().channel_id, "a");
            assert!(!s.acknowledge(unseen, 200));
            ack(&mut s, 200);
            assert!(!s.tick(100_000));
            assert!(s.history().is_empty());
            s.resume(100_000);
            assert!(!s.tick(100_001));
        }
    }

    #[test]
    fn recovery_begins_after_return_ack_and_blocks_both_kinds() {
        let mut s = scheduler();
        ack(&mut s, 0);
        admit(&mut s, InterruptKind::Aircraft, "plane", 3_000);
        assert!(s.tick(48_000));
        ack(&mut s, 49_000);
        s.set_events(vec![event(InterruptKind::Space, "iss", 48_001)]);
        assert!(!s.tick(58_999));
        assert!(s.tick(59_000));
        assert_eq!(s.presentation().unwrap().kind, "space");
    }

    #[test]
    fn pause_freezes_protected_normal_playback() {
        let mut s = scheduler();
        ack(&mut s, 0);
        admit(&mut s, InterruptKind::Aircraft, "plane", 100);
        s.next(200);
        ack(&mut s, 200);
        s.pause(1_200);
        s.resume(50_000);
        s.set_events(vec![event(InterruptKind::Space, "pass", 50_000)]);
        assert!(!s.tick(58_999));
        assert!(s.tick(59_000));
        assert_eq!(s.presentation().unwrap().kind, "space");
    }

    #[test]
    fn queue_chains_at_dwell_end_and_recovers_only_after_the_last_event() {
        let mut s = scheduler();
        ack(&mut s, 0);
        admit(&mut s, InterruptKind::Aircraft, "plane", 100);
        let mut expired = event(InterruptKind::Space, "expired", 100);
        expired.valid_until_ms = 45_100;
        s.set_events(vec![expired, event(InterruptKind::Space, "pass", 100)]);
        assert!(s.tick(45_100));
        assert_eq!(s.presentation().unwrap().kind, "space");
        ack(&mut s, 45_100);
        assert!(s.tick(90_100));
        assert_eq!(s.presentation().unwrap().kind, "ordinary");
        ack(&mut s, 90_100);
        s.set_events(vec![event(InterruptKind::Space, "later", 90_100)]);
        assert!(!s.tick(100_099));
        assert!(s.tick(100_100));
        assert_eq!(s.presentation().unwrap().channel_id, "later");
    }

    #[test]
    fn configured_cooldown_keeps_fifo_head_waiting_without_losing_the_queue() {
        let mut s = Scheduler::with_policy(
            vec![card("a")],
            "2026-10-12".into(),
            vec![],
            0,
            Policy {
                aircraft_cooldown_ms: 60_000,
                ..Policy::default()
            },
        );
        ack(&mut s, 0);
        admit(&mut s, InterruptKind::Aircraft, "first", 100);
        s.set_events(vec![
            event(InterruptKind::Aircraft, "second", 200),
            event(InterruptKind::Space, "third", 200),
        ]);
        assert!(s.tick(45_100));
        assert_eq!(s.presentation().unwrap().kind, "ordinary");
        ack(&mut s, 45_100);
        assert!(!s.tick(60_099));
        assert!(s.tick(60_100));
        assert_eq!(s.presentation().unwrap().channel_id, "second");
        ack(&mut s, 60_100);
        assert!(s.tick(105_100));
        assert_eq!(s.presentation().unwrap().channel_id, "third");
    }

    #[test]
    fn full_queue_keeps_older_arrivals_but_still_refreshes_existing_entries() {
        let mut s = scheduler();
        s.set_events(
            (0..=MAX_PENDING_EVENTS)
                .map(|index| event(InterruptKind::Space, &index.to_string(), 0))
                .collect(),
        );
        assert_eq!(s.events.len(), MAX_PENDING_EVENTS);
        let mut updated = event(InterruptKind::Space, "0", 100);
        updated.card.parts[0].lines = vec!["updated".into()];
        s.set_events(vec![event(InterruptKind::Space, "overflow", 100), updated]);
        assert_eq!(s.events.len(), MAX_PENDING_EVENTS);
        assert_eq!(s.events[0].event.card.parts[0].lines, ["updated"]);
        assert_eq!(s.events.last().unwrap().event.event_id, "255");
        assert!(!s.test_interrupt(InterruptKind::Aircraft, card("test"), 100));
    }

    #[test]
    fn queued_test_controls_never_preempt_or_consume_real_quota() {
        let mut s = scheduler();
        ack(&mut s, 0);
        admit(&mut s, InterruptKind::Aircraft, "plane", 100);
        s.set_interrupt_enabled(InterruptKind::Space, false, 150);
        assert!(s.test_interrupt(InterruptKind::Space, card("test-one"), 200));
        assert!(s.test_interrupt(InterruptKind::Space, card("test-two"), 300));
        assert_eq!(s.presentation().unwrap().channel_id, "plane");
        assert!(!s.tick(45_099));
        assert!(s.tick(45_100));
        assert_eq!(s.presentation().unwrap().channel_id, "test-one");
        ack(&mut s, 45_100);
        assert!(s.tick(90_100));
        assert_eq!(s.presentation().unwrap().channel_id, "test-two");
        ack(&mut s, 90_100);
        assert_eq!(s.history().len(), 1);
        assert!(s.tick(135_100));
        assert_eq!(s.presentation().unwrap().channel_id, "a");
    }

    #[test]
    fn later_interrupt_part_timeout_restores_ordinary_without_recounting_quota() {
        let mut s = scheduler();
        ack(&mut s, 0);
        let mut plane = event(InterruptKind::Aircraft, "plane", 100);
        plane.card = multipart("plane", 2);
        s.set_events(vec![plane, event(InterruptKind::Space, "next", 100)]);
        assert!(s.tick(100));
        ack(&mut s, 100);
        assert!(s.tick(45_100));
        assert_eq!(s.presentation().unwrap().part, 1);
        let unseen_sequence = s.presentation().unwrap().sequence;
        assert!(!s.acknowledge(unseen_sequence, 48_100));
        assert!(s.tick(48_100));
        assert_eq!(s.presentation().unwrap().kind, "ordinary");
        assert_eq!(s.history().len(), 1);
        ack(&mut s, 48_100);
        assert!(!s.tick(58_099));
        assert!(s.tick(58_100));
        assert_eq!(s.presentation().unwrap().channel_id, "next");
    }

    #[test]
    fn same_priority_never_replaces_an_active_interrupt() {
        let mut s = scheduler();
        ack(&mut s, 0);
        admit(&mut s, InterruptKind::Space, "first", 1_000);
        s.set_events(vec![event(InterruptKind::Space, "second", 2_000)]);
        assert!(!s.tick(2_000));
        assert_eq!(s.presentation().unwrap().item_id, "first-item");
        assert!(s.tick(46_000));
        assert_eq!(s.presentation().unwrap().item_id, "second-item");
    }

    #[test]
    fn rolling_combined_cap_does_not_reset_at_clock_hour() {
        let history = (0..3)
            .map(|i| Start {
                kind: InterruptKind::Space,
                event_id: format!("old-{i}"),
                started_at_ms: 3_599_000 - i * 1_000,
            })
            .collect();
        let mut s = Scheduler::with_policy(
            vec![card("a")],
            "2026-10-12".into(),
            history,
            3_600_000,
            Policy {
                combined_limit: 3,
                ..Policy::default()
            },
        );
        ack(&mut s, 3_600_000);
        s.set_events(vec![event(InterruptKind::Space, "new", 3_600_000)]);
        assert!(!s.tick(3_600_001));
        s.reconnect(7_199_000);
        ack(&mut s, 7_199_000);
        admit(&mut s, InterruptKind::Space, "new", 7_199_000);
    }

    #[test]
    fn custom_aircraft_limits_and_cooldown_remain_enforced() {
        let history = vec![
            Start {
                kind: InterruptKind::Aircraft,
                event_id: "one".into(),
                started_at_ms: 0,
            },
            Start {
                kind: InterruptKind::Aircraft,
                event_id: "two".into(),
                started_at_ms: 1_200_000,
            },
        ];
        let policy = Policy {
            combined_limit: 3,
            aircraft_limit: 2,
            aircraft_cooldown_ms: 1_200_000,
            ..Policy::default()
        };
        let mut s = Scheduler::with_policy(
            vec![card("a")],
            "2026-10-12".into(),
            history,
            2_400_000,
            policy.clone(),
        );
        ack(&mut s, 2_400_000);
        s.set_events(vec![event(InterruptKind::Aircraft, "three", 2_400_000)]);
        assert!(!s.tick(2_400_000));
        assert!(s.can_poll_aircraft());
        s.set_interrupt_enabled(InterruptKind::Aircraft, false, 2_400_001);
        admit(&mut s, InterruptKind::Space, "iss", 2_400_001);
        let history = vec![Start {
            kind: InterruptKind::Aircraft,
            event_id: "one".into(),
            started_at_ms: 0,
        }];
        let mut s = Scheduler::with_policy(
            vec![card("a")],
            "2026-10-12".into(),
            history,
            1_199_999,
            policy,
        );
        ack(&mut s, 1_199_999);
        s.set_events(vec![event(InterruptKind::Aircraft, "two", 1_199_999)]);
        assert!(!s.tick(1_199_999));
        assert!(s.tick(1_200_000));
    }

    #[test]
    fn aircraft_polling_continues_during_cooldown_and_stops_when_paused_or_disabled() {
        let mut s = Scheduler::with_policy(
            vec![card("a")],
            "2026-10-12".into(),
            vec![],
            0,
            Policy {
                aircraft_cooldown_ms: 60_000,
                ..Policy::default()
            },
        );
        assert!(s.can_poll_aircraft());
        ack(&mut s, 0);
        admit(&mut s, InterruptKind::Aircraft, "plane", 100);
        assert!(s.can_poll_aircraft());
        s.pause(200);
        assert!(!s.can_poll_aircraft());
        s.resume(300);
        s.set_interrupt_enabled(InterruptKind::Aircraft, false, 300);
        assert!(!s.can_poll_aircraft());
        s.set_interrupt_enabled(InterruptKind::Aircraft, true, 300);
        s.set_catalog(vec![], "2026-10-12".into());
        assert!(!s.can_poll_aircraft());
    }

    #[test]
    fn identity_history_survives_restart_and_aircraft_expires_after_24_hours() {
        let history = vec![
            Start {
                kind: InterruptKind::Aircraft,
                event_id: "plane".into(),
                started_at_ms: 0,
            },
            Start {
                kind: InterruptKind::Space,
                event_id: "pass".into(),
                started_at_ms: 0,
            },
        ];
        let mut s = Scheduler::new(vec![card("a")], "2026-10-12".into(), history, 23 * HOUR_MS);
        ack(&mut s, 23 * HOUR_MS);
        s.set_events(vec![
            event(InterruptKind::Aircraft, "plane", 23 * HOUR_MS),
            event(InterruptKind::Space, "pass", 23 * HOUR_MS),
        ]);
        assert!(!s.tick(23 * HOUR_MS));
        s.reconnect(24 * HOUR_MS);
        ack(&mut s, 24 * HOUR_MS);
        admit(&mut s, InterruptKind::Aircraft, "plane", 24 * HOUR_MS);
        assert_eq!(s.history().len(), 2);
        assert!(s.history().iter().any(|start| start.event_id == "pass"));
    }

    #[test]
    fn polls_preserve_fifo_update_pending_snapshots_and_deduplicate_active_events() {
        let mut s = scheduler();
        ack(&mut s, 0);
        let mut events = vec![
            event(InterruptKind::Aircraft, "air", 100),
            event(InterruptKind::Space, "z", 100),
            event(InterruptKind::Space, "a", 100),
        ];
        events[0].score = 999;
        s.set_events(events);
        assert!(s.has_pending_aircraft("air"));
        assert!(!s.has_pending_aircraft("z"));
        assert!(s.tick(100));
        assert_eq!(s.presentation().unwrap().channel_id, "air");
        assert!(!s.has_pending_aircraft("air"));
        let mut updated = event(InterruptKind::Space, "a", 200);
        updated.card.parts[0].lines = vec!["updated".into()];
        s.set_events(vec![updated, event(InterruptKind::Aircraft, "air", 200)]);
        assert_eq!(s.events.len(), 2);
        ack(&mut s, 100);
        s.set_events(vec![]);
        assert!(s.tick(45_100));
        assert_eq!(s.presentation().unwrap().channel_id, "z");
        ack(&mut s, 45_100);
        assert!(s.tick(90_100));
        assert_eq!(s.presentation().unwrap().channel_id, "a");
        assert_eq!(s.presentation().unwrap().message.lines, ["updated"]);
        ack(&mut s, 90_100);
        s.set_events(vec![event(InterruptKind::Aircraft, "air", 90_100)]);
        assert!(s.events.is_empty());
        assert!(s.tick(135_100));
        assert_eq!(s.presentation().unwrap().kind, "ordinary");
    }

    #[test]
    fn expired_events_and_disabled_interrupts_do_not_replay() {
        let mut s = scheduler();
        ack(&mut s, 0);
        let mut expired = event(InterruptKind::Aircraft, "expired", 0);
        expired.valid_until_ms = 100;
        s.set_events(vec![expired]);
        assert!(!s.tick(100));
        admit(&mut s, InterruptKind::Aircraft, "plane", 200);
        s.set_interrupt_enabled(InterruptKind::Aircraft, false, 201);
        assert_eq!(s.presentation().unwrap().kind, "ordinary");
        ack(&mut s, 201);
        s.set_events(vec![event(InterruptKind::Aircraft, "other", 1_300_000)]);
        assert!(!s.tick(202));
    }

    #[test]
    fn disabling_interrupts_never_admits_another_pending_kind() {
        let mut s = scheduler();
        ack(&mut s, 0);
        s.set_events(vec![event(InterruptKind::Space, "pass", 100)]);
        s.set_interrupt_enabled(InterruptKind::Aircraft, false, 100);
        assert_eq!(s.presentation().unwrap().kind, "ordinary");
        s.set_interrupt_enabled(InterruptKind::Space, false, 100);
        assert!(!s.tick(100));
    }

    #[test]
    fn disabled_or_date_expired_saved_cards_are_reselected() {
        let mut s = scheduler();
        ack(&mut s, 0);
        admit(&mut s, InterruptKind::Aircraft, "plane", 100);
        s.set_catalog(vec![card("b")], "2026-10-12".into());
        s.next(200);
        assert_eq!(s.presentation().unwrap().channel_id, "b");

        let mut yesterday = card("a");
        yesterday.valid_on = Some("2026-10-12".into());
        let mut s = Scheduler::new(vec![yesterday], "2026-10-12".into(), vec![], 0);
        ack(&mut s, 0);
        admit(&mut s, InterruptKind::Space, "pass", 100);
        let mut today = card("a");
        today.item_id = "today".into();
        today.valid_on = Some("2026-10-13".into());
        s.set_catalog(vec![today], "2026-10-13".into());
        s.next(200);
        assert_eq!(s.presentation().unwrap().item_id, "today");
    }

    #[test]
    fn removing_multiple_channels_preserves_the_rotation_successor() {
        let mut s = Scheduler::new(
            vec![card("a"), card("b"), card("c"), card("d")],
            "2026-10-12".into(),
            vec![],
            0,
        );
        s.next(0);
        s.next(0);
        ack(&mut s, 0);
        assert_eq!(s.presentation().unwrap().channel_id, "c");
        admit(&mut s, InterruptKind::Space, "pass", 100);
        s.set_catalog(vec![card("b"), card("d")], "2026-10-12".into());
        s.next(200);
        assert_eq!(s.presentation().unwrap().channel_id, "d");
    }

    #[test]
    fn disabling_active_channels_applies_when_settled_even_while_paused() {
        let mut s = scheduler();
        ack(&mut s, 0);
        s.pause(100);
        s.set_catalog(vec![card("b")], "2026-10-12".into());
        assert!(s.tick(100));
        assert_eq!(s.presentation().unwrap().channel_id, "b");
        assert!(s.is_paused());
        ack(&mut s, 200);
        s.set_catalog(vec![], "2026-10-12".into());
        assert!(s.tick(300));
        assert!(s.presentation().is_none());
    }

    #[test]
    fn disabling_during_transition_waits_for_ack_or_timeout() {
        let mut s = scheduler();
        s.set_catalog(vec![card("b")], "2026-10-12".into());
        assert!(!s.tick(500));
        assert_eq!(s.presentation().unwrap().channel_id, "a");
        ack(&mut s, 1_000);
        assert!(s.tick(1_000));
        assert_eq!(s.presentation().unwrap().channel_id, "b");
        s.set_catalog(vec![], "2026-10-12".into());
        assert!(s.tick(4_000));
        assert!(s.presentation().is_none());
    }

    #[test]
    fn all_off_blanks_active_interrupts_even_when_paused_and_discards_saved_content() {
        for kind in [InterruptKind::Aircraft, InterruptKind::Space] {
            for paused in [false, true] {
                let mut s = scheduler();
                ack(&mut s, 0);
                admit(&mut s, kind, "interrupt", 100);
                if paused {
                    s.pause(150);
                }
                s.set_events(vec![event(InterruptKind::Space, "pending", 200)]);
                s.set_catalog(vec![], "2026-10-12".into());
                assert!(s.tick(200));
                assert!(s.presentation().is_none());
                assert!(s.saved.is_none());
                assert_eq!(s.is_paused(), paused);
                assert!(!s.tick(250));

                // A request already in flight when all-off was selected must not replay later.
                s.set_events(vec![event(InterruptKind::Space, "late", 300)]);
                let mut updated = card("a");
                updated.item_id = "new-a".into();
                s.set_catalog(vec![updated], "2026-10-12".into());
                assert!(s.tick(400));
                assert_eq!(s.presentation().unwrap().item_id, "new-a");
                ack(&mut s, 400);
                s.resume(400);
                assert!(!s.tick(10_400));
                assert_eq!(s.history().len(), 1);
            }
        }
    }

    #[test]
    fn all_off_during_interrupt_transition_waits_for_ack_or_watchdog() {
        for acknowledge in [false, true] {
            let mut s = scheduler();
            ack(&mut s, 0);
            s.set_events(vec![event(InterruptKind::Aircraft, "plane", 100)]);
            assert!(s.tick(100));
            s.set_catalog(vec![], "2026-10-12".into());
            assert!(!s.tick(200));
            assert_eq!(s.presentation().unwrap().kind, "aircraft");
            if acknowledge {
                ack(&mut s, 300);
            }
            assert!(s.tick(if acknowledge { 300 } else { 3_100 }));
            assert!(s.presentation().is_none());
            assert!(s.saved.is_none());
            assert_eq!(s.history().len(), usize::from(acknowledge));
        }
    }

    #[test]
    fn an_event_that_expires_during_its_transition_still_counts_if_seen() {
        let mut s = scheduler();
        ack(&mut s, 0);
        let mut plane = event(InterruptKind::Aircraft, "plane", 100);
        plane.valid_until_ms = 200;
        s.set_events(vec![plane]);
        assert!(s.tick(100));
        ack(&mut s, 300);
        assert_eq!(s.history().len(), 1);
    }

    #[test]
    fn reconnect_discards_candidates_and_interrupts_but_keeps_pause_and_history() {
        let mut s = scheduler();
        ack(&mut s, 0);
        admit(&mut s, InterruptKind::Aircraft, "plane", 100);
        s.set_events(vec![event(InterruptKind::Space, "old-pass", 200)]);
        s.pause(200);
        s.reconnect(300);
        assert!(s.is_paused());
        assert_eq!(s.presentation().unwrap().channel_id, "a");
        assert_eq!(s.history().len(), 1);
        ack(&mut s, 300);
        assert!(!s.tick(50_000));
        s.resume(50_000);
        assert!(!s.tick(94_999));
        assert!(s.tick(95_000));
        assert_eq!(s.presentation().unwrap().channel_id, "b");
    }

    #[test]
    fn test_interrupt_does_not_change_real_history_or_quotas() {
        let mut s = scheduler();
        ack(&mut s, 0);
        assert!(s.test_interrupt(InterruptKind::Aircraft, card("test"), 100));
        ack(&mut s, 100);
        assert!(s.history().is_empty());
        assert!(!s.take_history_changed());
        s.next(200);
        ack(&mut s, 200);
        admit(&mut s, InterruptKind::Aircraft, "real", 10_200);
        assert_eq!(s.history().len(), 1);
    }

    #[test]
    fn empty_or_invalid_catalog_never_spins_and_can_recover() {
        let mut invalid = card("invalid");
        invalid.dwell_ms = 0;
        let mut s = Scheduler::new(vec![invalid], "2026-10-12".into(), vec![], 0);
        assert!(s.presentation().is_none());
        assert!(!s.tick(100));
        s.next(200);
        s.previous(201);
        assert!(s.presentation().is_none());
        s.set_catalog(vec![card("ready")], "2026-10-12".into());
        assert!(s.tick(300));
        assert_eq!(s.presentation().unwrap().sequence, 1);
    }
}
