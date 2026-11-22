use crate::{
    aircraft::{self, AircraftBatch},
    aircraft_history::DailyAircraftHistory,
    alerts::{self, AlertsSnapshot},
    config::Config,
    content::Context,
    earthquakes::{self, EarthquakeSnapshot},
    model::{Card, InterruptKind, Message, Presentation},
    pack::Pack,
    polling::Budget,
    providers::{self, Location, ProviderError, WeatherSnapshot},
    registry::{self, Adapter, ChannelDefinition, Feed},
    route::{self, RouteCache, RouteCacheMetadata, RouteRefreshRequest},
    scheduler::{OrdinaryPool, Scheduler},
    store::Store,
};
use chrono::Utc;
use serde::Serialize;
use std::{
    collections::HashMap,
    path::Path,
    time::{Duration, Instant},
};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardSnapshot {
    pub schema_version: u32,
    pub revision: u64,
    pub display: crate::config::DisplayConfig,
    pub frame: Option<Presentation>,
    pub paused: bool,
    pub demo: bool,
    pub credit: String,
}

pub struct Runtime {
    pub config: Config,
    store: Store,
    scheduler: Scheduler,
    pack: Pack,
    location: Option<Location>,
    weather: Option<WeatherSnapshot>,
    alerts: Option<AlertsSnapshot>,
    earthquakes: Option<EarthquakeSnapshot>,
    diagnostics: Vec<String>,
    available: Vec<String>,
    date: String,
    revision: u64,
    epoch: i64,
    started: Instant,
    last_tick: i64,
    next_composition: i64,
    location_budget: Budget,
    weather_budget: Budget,
    alerts_budget: Budget,
    earthquakes_budget: Budget,
    aircraft_budget: Budget,
    route_budget: Budget,
    route_cache: Option<RouteCache>,
    route_metadata: Option<RouteCacheMetadata>,
    aircraft_batch: Option<AircraftBatch>,
    routes_in_flight: bool,
    aircraft_in_flight: bool,
    accept_aircraft_result: bool,
    refresh_in_flight: bool,
    display_ready: bool,
    dirty: bool,
}

pub enum RefreshRequest {
    Location(String),
    Weather(Location),
    Alerts(Location),
    Earthquakes,
}
pub enum RefreshResult {
    Location(Result<Location, ProviderError>),
    Weather(Result<WeatherSnapshot, ProviderError>),
    Alerts(Result<AlertsSnapshot, ProviderError>),
    Earthquakes(Result<EarthquakeSnapshot, ProviderError>),
}
impl RefreshRequest {
    pub async fn run(self, client: &reqwest::Client) -> RefreshResult {
        match self {
            Self::Location(zip) => {
                RefreshResult::Location(providers::resolve_zip(client, &zip).await)
            }
            Self::Weather(location) => {
                RefreshResult::Weather(providers::fetch_weather(client, &location).await)
            }
            Self::Alerts(location) => {
                RefreshResult::Alerts(alerts::fetch_alerts(client, &location).await)
            }
            Self::Earthquakes => {
                RefreshResult::Earthquakes(earthquakes::fetch_earthquakes(client).await)
            }
        }
    }
}

impl Runtime {
    pub fn open(config: Config) -> Result<Self, String> {
        config.validate()?;
        // Demo state cannot contaminate real feed caches or event history.
        let store = Store::open(if config.demo {
            Path::new(":memory:")
        } else {
            &config.database
        })?;
        let mut diagnostics = Vec::new();
        let location = match store.get::<Location>("location") {
            Ok(Some(l)) if l.validate().is_ok() => Some(l),
            Ok(_) => None,
            Err(error) => {
                diagnostics.push(error);
                None
            }
        };
        let weather = location.as_ref().and_then(|l| {
            match store.get::<WeatherSnapshot>(&format!("weather:{}", l.postal_code)) {
                Ok(value) => value,
                Err(e) => {
                    diagnostics.push(e);
                    None
                }
            }
        });
        let alerts = match store.get::<AlertsSnapshot>("alerts") {
            Ok(value) => value,
            Err(error) => {
                diagnostics.push(error);
                None
            }
        };
        let earthquakes = match store.get::<EarthquakeSnapshot>("earthquakes") {
            Ok(value) => value,
            Err(error) => {
                diagnostics.push(error);
                None
            }
        };
        let pack = match config.content_pack.as_ref() {
            Some(path) => Pack::load(path)?,
            None => Pack::bundled()?,
        };
        let now = Utc::now().timestamp_millis();
        let history = store.history()?;
        let mut scheduler = Scheduler::with_policy(
            vec![],
            String::new(),
            history,
            now,
            config.interrupts.policy.clone(),
        );
        scheduler
            .restore_ordinary_history(store.get("history:ordinary_events")?.unwrap_or_default());
        scheduler.set_interrupt_enabled(InterruptKind::Aircraft, config.interrupts.aircraft, now);
        scheduler.set_interrupt_enabled(InterruptKind::Space, config.interrupts.space, now);
        let location_budget = store.get("budget:location")?.unwrap_or_default();
        let mut weather_budget: Budget = store.get("budget:weather")?.unwrap_or_default();
        let mut alerts_budget: Budget = store.get("budget:alerts")?.unwrap_or_default();
        let mut earthquakes_budget: Budget = store.get("budget:earthquakes")?.unwrap_or_default();
        let aircraft_budget = store.get("budget:aircraft")?.unwrap_or_default();
        let mut route_budget: Budget = store.get("budget:vrs_routes")?.unwrap_or_default();
        let route_cache = if config.demo || config.database == Path::new(":memory:") {
            None
        } else {
            match RouteCache::open(config.database.with_extension("routes.sqlite3")) {
                Ok(cache) => Some(cache),
                Err(error) => {
                    diagnostics.push(format!("Route cache unavailable: {error}"));
                    None
                }
            }
        };
        let route_metadata = match route_cache.as_ref().map(RouteCache::metadata).transpose() {
            Ok(metadata) => metadata.flatten(),
            Err(error) => {
                diagnostics.push(error);
                None
            }
        };
        if let Some(metadata) = &route_metadata {
            route_budget.next_attempt_ms = route_budget.next_attempt_ms.max(
                metadata
                    .checked_at_ms
                    .saturating_add(config.providers.routes.interval_seconds as i64 * 1000),
            );
        }
        if let Some(weather) = &weather {
            weather_budget.next_attempt_ms = weather_budget.next_attempt_ms.max(
                weather.fetched_at.timestamp_millis()
                    + config.providers.weather.interval_seconds as i64 * 1000,
            );
        }
        if let Some(alerts) = &alerts {
            alerts_budget.next_attempt_ms = alerts_budget.next_attempt_ms.max(
                alerts
                    .fetched_at
                    .timestamp_millis()
                    .saturating_add(config.providers.alerts.interval_seconds as i64 * 1000),
            );
        }
        if let Some(earthquakes) = &earthquakes {
            earthquakes_budget.next_attempt_ms = earthquakes_budget.next_attempt_ms.max(
                earthquakes
                    .fetched_at
                    .timestamp_millis()
                    .saturating_add(config.providers.earthquakes.interval_seconds as i64 * 1000),
            );
        }
        let mut runtime = Self {
            config,
            store,
            scheduler,
            pack,
            location,
            weather,
            alerts,
            earthquakes,
            diagnostics,
            available: vec![],
            date: String::new(),
            revision: 1,
            epoch: now,
            started: Instant::now(),
            last_tick: now,
            next_composition: now,
            location_budget,
            weather_budget,
            alerts_budget,
            earthquakes_budget,
            aircraft_budget,
            route_budget,
            route_cache,
            route_metadata,
            aircraft_batch: None,
            routes_in_flight: false,
            aircraft_in_flight: false,
            accept_aircraft_result: false,
            refresh_in_flight: false,
            display_ready: false,
            dirty: false,
        };
        runtime.compose(now)?;
        Ok(runtime)
    }

    fn now(&self) -> i64 {
        self.epoch + self.started.elapsed().as_millis() as i64
    }
    fn diagnose(&mut self, error: String) {
        if self.diagnostics.last() != Some(&error) {
            self.diagnostics.push(error);
            self.dirty = true;
        }
        if self.diagnostics.len() > 12 {
            self.diagnostics.remove(0);
        }
    }
    fn compose(&mut self, now: i64) -> Result<(), String> {
        let context = Context {
            now: Utc::now(),
            location: self.resolved_location(),
            weather: self.weather.as_ref(),
            alerts: self.alerts.as_ref(),
            earthquakes: self.earthquakes.as_ref(),
        };
        let date = context
            .local_date()
            .map_or_else(String::new, |d| d.to_string());
        let mut available = Vec::new();
        let mut pools = HashMap::new();
        for definition in registry::CHANNELS {
            if let Adapter::Generated(channel) = definition.adapter {
                let candidates = channel.candidates(&context);
                if let Some(card) = candidates.first() {
                    available.push(card.clone());
                }
                if let Some(min_repeat_ms) = channel.repeat_after_ms() {
                    pools.insert(
                        definition.id.to_string(),
                        OrdinaryPool {
                            candidates,
                            min_repeat_ms,
                        },
                    );
                }
            }
        }
        if let Some(date) = context.local_date() {
            available.extend(self.pack.cards(date, &self.store)?);
        }
        self.dirty |= self.date != date;
        self.date = date;
        if self.config.demo {
            pools.clear();
            available = vec![
                demo_card("home_weather", "HOME WEATHER", &self.date),
                demo_card("word_of_day", "THE WORD DESK", &self.date),
                demo_card("date_math", "TODAY'S NUMBER", &self.date),
            ];
        }
        let available_ids: Vec<_> = available.iter().map(|c| c.channel_id.clone()).collect();
        self.dirty |= self.available != available_ids;
        self.available = available_ids;
        let mut cards = Vec::new();
        for channel in self.config.channels.iter().filter(|c| c.enabled) {
            if let Some(card) = available.iter().find(|c| c.channel_id == channel.id) {
                let mut card = card.clone();
                card.dwell_ms = channel.dwell_ms;
                cards.push(card);
                if let Some(pool) = pools.get_mut(&channel.id) {
                    for candidate in &mut pool.candidates {
                        candidate.dwell_ms = channel.dwell_ms;
                        *candidate = candidate
                            .clone()
                            .fit(self.config.display.rows, self.config.display.columns);
                    }
                }
            }
        }
        pools.retain(|id, _| {
            self.config
                .channels
                .iter()
                .any(|channel| channel.enabled && channel.id == *id)
        });
        let fallback = self.has_enabled_channels().then(|| {
            Card {
                channel_id: "fallback".into(),
                item_id: "almanac".into(),
                parts: vec![Message {
                    cells: vec![],
                    id: "almanac".into(),
                    lines: vec![
                        "AMBIENT ALMANAC".into(),
                        String::new(),
                        "A LITTLE CURIOSITY IN GOOD TIME".into(),
                    ],
                }],
                dwell_ms: 45_000,
                valid_on: None,
                valid_until_ms: None,
            }
            .fit(self.config.display.rows, self.config.display.columns)
        });
        if cards.is_empty() {
            cards.extend(fallback.clone());
        }
        let cards = cards
            .into_iter()
            .map(|card| {
                let mut card = card.fit(self.config.display.rows, self.config.display.columns);
                self.pack.style_card(&mut card, self.config.display.columns);
                card
            })
            .collect();
        self.scheduler.set_ordinary_pools(pools, fallback);
        self.scheduler.set_catalog(cards, self.date.clone());
        self.next_composition = now + 60_000;
        Ok(())
    }

    pub fn tick(&mut self) -> bool {
        let mut now = self.now();
        let wall = Utc::now().timestamp_millis();
        let mut changed = std::mem::take(&mut self.dirty);
        // Reanchor after sleep or a clock correction; never play a missed-event backlog.
        if now - self.last_tick > 60_000 || (wall - now).abs() > 5_000 {
            self.epoch = wall;
            self.started = Instant::now();
            now = wall;
            if let Err(e) = self.compose(now) {
                self.diagnose(e);
            }
            self.scheduler.reconnect(now);
            self.aircraft_batch = None;
            self.accept_aircraft_result = false;
            changed = true;
        }
        self.last_tick = now;
        if now >= self.next_composition {
            if let Err(e) = self.compose(now) {
                self.diagnose(e);
                self.next_composition = now + 60_000;
            }
        }
        if self.display_ready {
            changed |= self.scheduler.tick(now);
        }
        self.persist_history();
        changed |= std::mem::take(&mut self.dirty);
        if changed {
            self.revision += 1;
        }
        changed
    }
    fn persist_history(&mut self) {
        if self.scheduler.take_ordinary_history_changed() {
            self.dirty = true;
            if let Err(error) = self.store.put(
                "history:ordinary_events",
                &self.scheduler.ordinary_history(),
            ) {
                self.diagnose(format!(
                    "Channel rotation history could not be saved: {error}"
                ));
            }
        }
        if self.scheduler.take_history_changed() {
            if let Err(e) = self.store.save_history(self.scheduler.history()) {
                self.diagnose(format!("Interrupt history could not be saved: {e}"));
                let now = self.now();
                self.scheduler
                    .set_interrupt_enabled(InterruptKind::Aircraft, false, now);
                self.scheduler
                    .set_interrupt_enabled(InterruptKind::Space, false, now);
                self.dirty = true;
            }
        }
    }
    pub fn ready(&mut self) -> BoardSnapshot {
        let now = self.now();
        self.display_ready = true;
        self.scheduler.reconnect(now);
        self.aircraft_batch = None;
        self.accept_aircraft_result = false;
        self.revision += 1;
        self.snapshot()
    }
    pub fn acknowledge(&mut self, sequence: u64) -> bool {
        let shown = self
            .scheduler
            .pending_aircraft_ack()
            .map(|(observation, card)| (observation.clone(), card.clone()));
        let now = self.now();
        let accepted = self.scheduler.acknowledge(sequence, now);
        if accepted {
            if let Some((observation, card)) = shown {
                if let Err(error) = self.store.mark_aircraft_shown(&observation, &card, now) {
                    self.aircraft_history_failed(error);
                }
            }
        }
        self.persist_history();
        accepted
    }
    pub fn snapshot(&self) -> BoardSnapshot {
        let credit = if self.config.demo {
            String::new()
        } else {
            match self.scheduler.presentation().map(|p| p.channel_id.as_str()) {
                Some("home_weather") => "Weather data by Open-Meteo".into(),
                Some("nws_alerts") => "National Weather Service".into(),
                Some("earthquakes") => "Earthquake data by USGS".into(),
                Some("aircraft") => {
                    "Aircraft data by ADSB.lol · ODbL · Listed routes: VRS / CC0".into()
                }
                _ => String::new(),
            }
        };
        BoardSnapshot {
            schema_version: 1,
            revision: self.revision,
            display: self.config.display.clone(),
            frame: self.scheduler.presentation().cloned(),
            paused: self.scheduler.is_paused(),
            demo: self.config.demo,
            credit,
        }
    }
    fn has_enabled_channels(&self) -> bool {
        self.config.channels.iter().any(|channel| {
            channel.enabled
                && registry::find(&channel.id).is_some_and(ChannelDefinition::implemented)
        })
    }

    fn resolved_location(&self) -> Option<&Location> {
        self.location.as_ref().filter(|location| {
            location.postal_code == self.config.location.postal_code && location.validate().is_ok()
        })
    }

    fn channel_state(&self, definition: &ChannelDefinition, enabled: bool) -> serde_json::Value {
        let ready_card = self.available.iter().any(|id| id == definition.id);
        let (available, status, detail) = if !definition.implemented() {
            (
                false,
                "Not implemented",
                if definition.test_action.is_some() {
                    "Live data is not connected yet. A labeled test card is available.".to_string()
                } else {
                    "This channel has no adapter yet and cannot produce cards.".to_string()
                },
            )
        } else if self.config.demo {
            (
                ready_card,
                "Demo",
                "Demo mode uses sample cards and does not poll live feeds.".into(),
            )
        } else if definition.feeds.contains(&Feed::Location) && self.resolved_location().is_none() {
            (
                false,
                "Waiting for location",
                if self.config.location.postal_code.is_empty() {
                    "Set your ZIP code in the configuration to use this feed.".into()
                } else {
                    "Waiting for the configured ZIP code and time zone to resolve.".into()
                },
            )
        } else if matches!(definition.adapter, Adapter::Aircraft) {
            if !self.has_enabled_channels() {
                (
                    false,
                    "Waiting for channels",
                    "Enable a rotation channel to collect and display aircraft.".into(),
                )
            } else if self.scheduler.is_paused() {
                (
                    false,
                    "Paused",
                    "Aircraft collection resumes with playback; saved history remains available."
                        .into(),
                )
            } else if enabled && !self.scheduler.can_poll_aircraft() {
                (false, "Stopped", "Aircraft collection stopped because history could not be saved. Check diagnostics before restarting.".into())
            } else if self.aircraft_budget.failures > 0 {
                (
                    false,
                    "Waiting for feed",
                    "The last refresh failed. Requests will retry within the configured budget."
                        .into(),
                )
            } else {
                (true, "Ready", "Nearby aircraft can join the playlist. Listed routes are optional; all qualifying entries are saved.".into())
            }
        } else if definition.feeds.contains(&Feed::Alerts) {
            match self.alerts.as_ref().filter(|snapshot| {
                snapshot.is_fresh(Utc::now())
                    && self.resolved_location().is_some_and(|location| snapshot.matches_location(location))
            }) {
                Some(snapshot) if snapshot.active_alerts(Utc::now()).next().is_none() => (
                    false, "No active alerts", "The latest NWS response has no active messages for this area; this channel skips the rotation.".into(),
                ),
                Some(_) => (true, "Ready", "Active NWS messages rotate one per visit and expire at their stated end time.".into()),
                None => (false, "Waiting for data", "No recent NWS response is available. Enable the channel to refresh its data.".into()),
            }
        } else if definition.feeds.contains(&Feed::Earthquakes) {
            match self.earthquakes.as_ref().filter(|snapshot| snapshot.is_fresh(Utc::now())) {
                Some(_) if !ready_card => (false, "No qualifying earthquakes", "No recent event meets the nearby or worldwide magnitude filters; this channel skips the rotation.".into()),
                Some(_) => (true, "Ready", "Nearby smaller events and major worldwide earthquakes rotate without repeating an event within two hours.".into()),
                None => (false, "Waiting for data", "No recent USGS response is available. Enable the channel to refresh its data.".into()),
            }
        } else if ready_card {
            (true, "Ready", "Content is ready for the playlist.".into())
        } else if matches!(definition.adapter, Adapter::Curated) {
            let count = self
                .pack
                .records
                .iter()
                .filter(|record| record.ready && record.kind == definition.id)
                .count();
            (
                false,
                "No content for today",
                if count == 0 {
                    "The loaded content pack has no ready entries for this channel.".into()
                } else {
                    "The loaded content pack has no eligible entry for the current local date."
                        .into()
                },
            )
        } else if definition.feeds.contains(&Feed::Weather) {
            (
                false,
                "Waiting for data",
                "No usable feed data is cached yet. Enable the channel to fetch its data.".into(),
            )
        } else {
            (
                false,
                "No content for today",
                "The local calculation has no card for the current date.".into(),
            )
        };
        serde_json::json!({"id":definition.id,"name":definition.name,"kind":if definition.interrupt_kind().is_some(){"interrupt"}else{"rotation"},
            "source":definition.source,"enabled":enabled && definition.implemented(),"available":available,
            "status":if !enabled && definition.implemented(){"Off"}else{status},"detail":detail,"capabilities":definition.capabilities()})
    }

    pub fn control_state(&self) -> serde_json::Value {
        let definitions: Vec<_> = self
            .config
            .channels
            .iter()
            .filter_map(|channel| {
                registry::find(&channel.id).map(|definition| (definition, channel.enabled))
            })
            .chain(registry::CHANNELS.iter().filter_map(|definition| {
                definition.interrupt_kind().map(|kind| {
                    (
                        definition,
                        match kind {
                            InterruptKind::Aircraft => self.config.interrupts.aircraft,
                            InterruptKind::Space => self.config.interrupts.space,
                        },
                    )
                })
            }))
            .collect();
        let channels: Vec<_> = definitions
            .iter()
            .map(|(definition, enabled)| self.channel_state(definition, *enabled))
            .collect();
        let providers: Vec<_> = registry::FEEDS.iter()
            .filter(|feed| definitions.iter().any(|(channel, _)| channel.feeds.contains(&feed.id)))
            .map(|feed| {
                let (policy, budget) = match feed.id {
                    Feed::Location => (&self.config.providers.location, &self.location_budget),
                    Feed::Weather => (&self.config.providers.weather, &self.weather_budget),
                    Feed::Alerts => (&self.config.providers.alerts, &self.alerts_budget),
                    Feed::Earthquakes => (&self.config.providers.earthquakes, &self.earthquakes_budget),
                    Feed::Aircraft => (&self.config.providers.aircraft, &self.aircraft_budget),
                    Feed::Routes => (&self.config.providers.routes, &self.route_budget),
                };
                serde_json::json!({"name":feed.name,"url":feed.url,"attribution":feed.attribution,
                    "intervalSeconds":policy.interval_seconds,"maxRequestsPerDay":policy.max_requests_per_day,
                    "requestsUsed":budget.attempts.iter().filter(|at| **at > Utc::now().timestamp_millis()-86_400_000).count()})
            }).collect();
        serde_json::json!({"historyDate":self.history_date(),"routeCache":self.route_metadata,"paused":self.scheduler.is_paused(),
            "postalCode":self.config.location.postal_code,"channels":channels,"diagnostics":self.diagnostics,
            "content":self.pack.audit(chrono::Datelike::year(&Utc::now())),"providers":providers,
            "scope":"Configured feeds and their current capabilities. Changes apply to this session."})
    }
    pub fn control(
        &mut self,
        action: &str,
        channel_id: Option<&str>,
        enabled: Option<bool>,
    ) -> Result<(), String> {
        let now = self.now();
        match action {
            "pause" => {
                self.scheduler.pause(now);
                self.aircraft_batch = None;
                self.accept_aircraft_result = false;
            }
            "resume" => {
                self.scheduler.resume(now);
            }
            "next" => {
                self.scheduler.next(now);
            }
            "previous" => {
                self.scheduler.previous(now);
            }
            "toggle" => {
                let definition = registry::find(channel_id.ok_or("channelId is required")?)
                    .ok_or("Unknown channel")?;
                if !definition.capabilities().toggle {
                    return Err("This channel does not support live playback yet".into());
                }
                let enabled = enabled.ok_or("enabled is required")?;
                if let Some(kind) = definition.interrupt_kind() {
                    match kind {
                        InterruptKind::Aircraft => self.config.interrupts.aircraft = enabled,
                        InterruptKind::Space => self.config.interrupts.space = enabled,
                    }
                    self.scheduler.set_interrupt_enabled(kind, enabled, now);
                    if kind == InterruptKind::Aircraft && !enabled {
                        self.aircraft_batch = None;
                        self.accept_aircraft_result = false;
                    }
                } else {
                    let channel = self
                        .config
                        .channels
                        .iter_mut()
                        .find(|channel| channel.id == definition.id)
                        .ok_or("Channel is not configured")?;
                    channel.enabled = enabled;
                    self.compose(now)?;
                    self.scheduler.tick(now);
                    if !self.has_enabled_channels() {
                        self.aircraft_batch = None;
                        self.accept_aircraft_result = false;
                    }
                }
            }
            _ => {
                let definition = registry::CHANNELS
                    .iter()
                    .find(|definition| definition.test_action == Some(action))
                    .ok_or("Unknown control action")?;
                let kind = definition
                    .interrupt_kind()
                    .ok_or("Channel has no test card")?;
                if !self.scheduler.test_interrupt(
                    kind,
                    demo_card(
                        "test",
                        &format!("TEST {}", definition.name.to_uppercase()),
                        &self.date,
                    ),
                    now,
                ) {
                    return Err(
                        "Test interrupt requires an unpaused board and space in the queue".into(),
                    );
                }
            }
        }
        self.revision += 1;
        Ok(())
    }
    fn needs_feed(&self, feed: Feed) -> bool {
        self.config.channels.iter().any(|channel| {
            channel.enabled
                && registry::find(&channel.id)
                    .is_some_and(|definition| definition.feeds.contains(&feed))
        })
    }

    pub fn begin_refresh(&mut self) -> Option<RefreshRequest> {
        if self.config.demo || self.refresh_in_flight || !self.has_enabled_channels() {
            return None;
        }
        let now = Utc::now().timestamp_millis();
        let location = self.resolved_location().cloned();
        let mut requests = Vec::new();
        if location.is_none()
            && !self.config.location.postal_code.is_empty()
            && (self.needs_feed(Feed::Location) || self.config.interrupts.aircraft)
        {
            requests.push(RefreshRequest::Location(
                self.config.location.postal_code.clone(),
            ));
        }
        if let Some(location) = location {
            if self.needs_feed(Feed::Alerts) {
                requests.push(RefreshRequest::Alerts(location.clone()));
            }
            if self.needs_feed(Feed::Weather) {
                requests.push(RefreshRequest::Weather(location));
            }
        }
        if self.needs_feed(Feed::Earthquakes) {
            requests.push(RefreshRequest::Earthquakes);
        }
        for request in requests {
            let (key, budget, policy) = match &request {
                RefreshRequest::Location(_) => (
                    "budget:location",
                    &mut self.location_budget,
                    &self.config.providers.location,
                ),
                RefreshRequest::Alerts(_) => (
                    "budget:alerts",
                    &mut self.alerts_budget,
                    &self.config.providers.alerts,
                ),
                RefreshRequest::Weather(_) => (
                    "budget:weather",
                    &mut self.weather_budget,
                    &self.config.providers.weather,
                ),
                RefreshRequest::Earthquakes => (
                    "budget:earthquakes",
                    &mut self.earthquakes_budget,
                    &self.config.providers.earthquakes,
                ),
            };
            if now < budget.next_attempt_ms {
                continue;
            }
            match self.store.claim_budget(key, now, policy) {
                Ok((saved, claimed)) => {
                    *budget = saved;
                    if !claimed {
                        continue;
                    }
                }
                Err(error) => {
                    self.diagnose(format!(
                        "Request budget could not be saved; polling skipped: {error}"
                    ));
                    continue;
                }
            }
            self.refresh_in_flight = true;
            return Some(request);
        }
        None
    }
    pub fn finish_refresh(&mut self, result: RefreshResult) {
        self.dirty = true;
        let now = Utc::now().timestamp_millis();
        self.refresh_in_flight = false;
        let (key, budget) = match result {
            RefreshResult::Location(result) => {
                match result {
                    Ok(location) => {
                        if self.location.as_ref() != Some(&location) {
                            self.weather = None;
                            self.alerts = None;
                        }
                        if let Err(e) = self.store.put("location", &location) {
                            self.diagnose(e);
                        }
                        self.location = Some(location);
                        self.location_budget
                            .success(now, &self.config.providers.location);
                    }
                    Err(error) => {
                        self.location_budget.failure(
                            now,
                            &self.config.providers.location,
                            error.retry_after_seconds,
                        );
                        self.diagnose(error.message);
                    }
                }
                ("budget:location", &self.location_budget)
            }
            RefreshResult::Weather(result) => {
                match result {
                    Ok(weather) => {
                        if let Some(location) = &self.location {
                            if let Err(e) = self
                                .store
                                .put(&format!("weather:{}", location.postal_code), &weather)
                            {
                                self.diagnose(e);
                            }
                        }
                        self.weather = Some(weather);
                        self.weather_budget
                            .success(now, &self.config.providers.weather);
                    }
                    Err(error) => {
                        self.weather_budget.failure(
                            now,
                            &self.config.providers.weather,
                            error.retry_after_seconds,
                        );
                        self.diagnose(error.message);
                    }
                }
                ("budget:weather", &self.weather_budget)
            }
            RefreshResult::Alerts(result) => {
                match result {
                    Ok(alerts) => {
                        if self
                            .resolved_location()
                            .is_some_and(|location| alerts.matches_location(location))
                        {
                            if let Err(error) = self.store.put("alerts", &alerts) {
                                self.diagnose(error);
                            }
                            self.alerts = Some(alerts);
                        }
                        self.alerts_budget
                            .success(now, &self.config.providers.alerts);
                    }
                    Err(error) => {
                        self.alerts_budget.failure(
                            now,
                            &self.config.providers.alerts,
                            error.retry_after_seconds,
                        );
                        self.diagnose(format!("NWS alerts: {}", error.message));
                    }
                }
                ("budget:alerts", &self.alerts_budget)
            }
            RefreshResult::Earthquakes(result) => {
                match result {
                    Ok(earthquakes) => {
                        if let Err(error) = self.store.put("earthquakes", &earthquakes) {
                            self.diagnose(error);
                        }
                        self.earthquakes = Some(earthquakes);
                        self.earthquakes_budget
                            .success(now, &self.config.providers.earthquakes);
                    }
                    Err(error) => {
                        self.earthquakes_budget.failure(
                            now,
                            &self.config.providers.earthquakes,
                            error.retry_after_seconds,
                        );
                        self.diagnose(format!("USGS earthquakes: {}", error.message));
                    }
                }
                ("budget:earthquakes", &self.earthquakes_budget)
            }
        };
        if let Err(e) = self.store.save_budget_result(key, budget) {
            self.diagnose(e);
        }
        if let Err(e) = self.compose(self.now()) {
            self.diagnose(e);
        }
    }
    pub fn begin_aircraft_refresh(&mut self) -> Option<Location> {
        if self.config.demo
            || !self.display_ready
            || !self.config.interrupts.aircraft
            || self.aircraft_in_flight
            || !self.has_enabled_channels()
            || !self.scheduler.can_poll_aircraft()
        {
            return None;
        }
        let location = self.location.clone()?;
        let now = Utc::now().timestamp_millis();
        if location.postal_code != self.config.location.postal_code
            || now < self.aircraft_budget.next_attempt_ms
        {
            return None;
        }
        match self
            .store
            .claim_budget("budget:aircraft", now, &self.config.providers.aircraft)
        {
            Ok((saved, claimed)) => {
                self.aircraft_budget = saved;
                if !claimed {
                    return None;
                }
            }
            Err(e) => {
                self.diagnose(format!(
                    "Request budget could not be saved; aircraft polling skipped: {e}"
                ));
                return None;
            }
        }
        self.aircraft_in_flight = true;
        self.accept_aircraft_result = true;
        Some(location)
    }
    pub fn finish_aircraft_refresh(&mut self, result: Result<AircraftBatch, ProviderError>) {
        self.dirty = true;
        self.aircraft_in_flight = false;
        let accepted = std::mem::take(&mut self.accept_aircraft_result);
        let now = Utc::now().timestamp_millis();
        match result {
            Ok(batch) => {
                self.aircraft_budget
                    .success(now, &self.config.providers.aircraft);
                if accepted && !self.scheduler.is_paused() {
                    self.aircraft_batch = Some(batch);
                    self.publish_aircraft();
                }
            }
            Err(error) => {
                self.aircraft_budget.failure(
                    now,
                    &self.config.providers.aircraft,
                    error.retry_after_seconds,
                );
                self.diagnose(error.message);
            }
        }
        if let Err(e) = self
            .store
            .save_budget_result("budget:aircraft", &self.aircraft_budget)
        {
            self.diagnose(e);
        }
    }

    fn publish_aircraft(&mut self) {
        if self.scheduler.is_paused() || !self.config.interrupts.aircraft {
            return;
        }
        let Some(batch) = &self.aircraft_batch else {
            return;
        };
        let now = Utc::now().timestamp_millis();
        let routes = match self
            .route_cache
            .as_ref()
            .map(|cache| cache.lookup(&batch.route_queries))
            .transpose()
        {
            Ok(routes) => routes.unwrap_or_default(),
            Err(error) => {
                self.diagnose(format!("Route lookup failed: {error}"));
                HashMap::new()
            }
        };
        let batch = self.aircraft_batch.as_ref().unwrap();
        let mut events = batch.events.clone();
        events.retain(|event| event.valid_until_ms > now);
        route::enrich_aircraft(&mut events, &batch.route_queries, &routes);
        if let Err(error) = self.store.record_aircraft(&events) {
            self.aircraft_history_failed(error);
            return;
        }
        for event in &mut events {
            event.card = aircraft::fit_card(
                event.card.clone(),
                self.config.display.rows,
                self.config.display.columns,
            );
        }
        self.scheduler.set_events(events);
    }

    pub fn begin_route_refresh(&mut self) -> Option<RouteRefreshRequest> {
        let now = Utc::now().timestamp_millis();
        if self.config.demo
            || self.routes_in_flight
            || !self.display_ready
            || !self.config.interrupts.aircraft
            || !self.scheduler.can_poll_aircraft()
            || !self.has_enabled_channels()
            || now < self.route_budget.next_attempt_ms
        {
            return None;
        }
        let request = self.route_cache.as_ref()?.refresh_request();
        // Reserve the release lookup and both possible assets before making any request.
        match self.store.claim_budget_requests(
            "budget:vrs_routes",
            now,
            &self.config.providers.routes,
            3,
        ) {
            Ok((saved, reserved)) => {
                self.route_budget = saved;
                if reserved != 3 {
                    return None;
                }
            }
            Err(error) => {
                self.diagnose(format!(
                    "Request budget could not be saved; route refresh skipped: {error}"
                ));
                return None;
            }
        }
        self.routes_in_flight = true;
        Some(request)
    }

    pub fn finish_route_refresh(&mut self, result: Result<RouteCacheMetadata, ProviderError>) {
        self.dirty = true;
        self.routes_in_flight = false;
        let now = Utc::now().timestamp_millis();
        match result {
            Ok(metadata) => {
                self.route_metadata = Some(metadata);
                self.route_budget
                    .success(now, &self.config.providers.routes);
                self.publish_aircraft();
            }
            Err(error) => {
                self.route_budget.failure(
                    now,
                    &self.config.providers.routes,
                    error.retry_after_seconds,
                );
                self.diagnose(error.message);
            }
        }
        if let Err(error) = self
            .store
            .save_budget_result("budget:vrs_routes", &self.route_budget)
        {
            self.diagnose(error);
        }
    }

    fn aircraft_history_failed(&mut self, error: String) {
        self.diagnose(format!(
            "Aircraft history could not be saved; aircraft display and polling stopped: {error}"
        ));
        self.scheduler
            .set_interrupt_enabled(InterruptKind::Aircraft, false, self.now());
        self.aircraft_batch = None;
        self.accept_aircraft_result = false;
        self.dirty = true;
    }

    fn history_date(&self) -> Option<String> {
        self.location
            .as_ref()
            .filter(|location| location.postal_code == self.config.location.postal_code)
            .and_then(|location| location.timezone.parse::<chrono_tz::Tz>().ok())
            .map(|timezone| {
                Utc::now()
                    .with_timezone(&timezone)
                    .format("%Y-%m-%d")
                    .to_string()
            })
    }

    pub fn aircraft_history(&self, date: &str) -> Result<DailyAircraftHistory, String> {
        self.store.aircraft_history(date)
    }

    pub fn export_aircraft_history(&self, date: &str) -> Result<std::path::PathBuf, String> {
        use std::io::Write;
        let history = self.aircraft_history(date)?;
        if self.config.demo || self.config.database == Path::new(":memory:") {
            return Err("History export requires a persistent live database.".into());
        }
        let directory = self
            .config
            .database
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("history");
        std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
        let directory = std::fs::canonicalize(directory).map_err(|e| e.to_string())?;
        let path = directory.join(format!("{date}.json"));
        let temporary = directory.join(format!(
            ".{date}-{}-{}.tmp",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap_or_default()
        ));
        let result = (|| {
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)
                .map_err(|e| e.to_string())?;
            let bytes = serde_json::to_vec_pretty(&history).map_err(|e| e.to_string())?;
            file.write_all(&bytes)
                .and_then(|_| file.sync_all())
                .map_err(|e| e.to_string())?;
            std::fs::rename(&temporary, &path).map_err(|e| e.to_string())?;
            Ok(path)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(temporary);
        }
        result
    }
}

pub fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("FlappyBoard/0.1 (personal ambient display)")
        .timeout(Duration::from_secs(15))
        .connect_timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::limited(3))
        .build()
        .map_err(|e| e.to_string())
}
pub(crate) fn demo_card(channel: &str, title: &str, date: &str) -> Card {
    let id = format!("demo:{channel}");
    Card {
        channel_id: channel.into(),
        item_id: id.clone(),
        parts: vec![Message {
            cells: vec![],
            id,
            lines: vec![
                "DEMO/TEST CONTENT".into(),
                String::new(),
                title.into(),
                String::new(),
                "PLAYBACK FIXTURE".into(),
                "NO LIVE EVENT".into(),
            ],
        }],
        dwell_ms: 45_000,
        valid_until_ms: None,
        valid_on: if date.is_empty() {
            None
        } else {
            Some(date.into())
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        content::{Channel, HomeWeather},
        route::RouteQuery,
    };
    use unicode_segmentation::UnicodeSegmentation;
    fn test_config() -> Config {
        Config {
            database: ":memory:".into(),
            display: crate::config::DisplayConfig {
                rows: 6,
                columns: 22,
                ..Default::default()
            },
            ..Default::default()
        }
    }
    fn live_runtime() -> Runtime {
        Runtime::open(test_config()).unwrap()
    }
    fn cached_location(zip: &str) -> Location {
        Location {
            postal_code: zip.into(),
            latitude: 42.36,
            longitude: -71.06,
            timezone: "America/New_York".into(),
            elevation: 0.,
        }
    }
    fn route_batch(now: i64) -> AircraftBatch {
        AircraftBatch {
            events: vec![crate::model::Interrupt {
                aircraft: None,
                kind: InterruptKind::Aircraft,
                event_id: "abcdef".into(),
                valid_until_ms: now + 900_000,
                score: 1,
                event_at_ms: now,
                card: demo_card("aircraft", "TEST AIRCRAFT", ""),
            }],
            route_queries: vec![RouteQuery {
                event_id: "abcdef".into(),
                callsign: "TEST123".into(),
                latitude: 42.36,
                longitude: -71.06,
            }],
        }
    }
    fn event_runtime(ids: &[&str]) -> Runtime {
        let mut config = test_config();
        config.location.postal_code = "02108".into();
        config
            .channels
            .retain(|channel| ids.contains(&channel.id.as_str()));
        config.interrupts.aircraft = false;
        let mut runtime = Runtime::open(config).unwrap();
        runtime.location = Some(cached_location("02108"));
        runtime.compose(runtime.now()).unwrap();
        runtime
    }
    fn alert_snapshot() -> AlertsSnapshot {
        let now = Utc::now();
        AlertsSnapshot {
            fetched_at: now,
            location: cached_location("02108"),
            alerts: vec![alerts::WeatherAlert {
                id: "urn:test:warning".into(),
                event: "Tornado Warning".into(),
                severity: "Extreme".into(),
                message_type: "Alert".into(),
                sent: now - chrono::Duration::minutes(1),
                effective: now - chrono::Duration::minutes(1),
                onset: Some(now),
                expires: now + chrono::Duration::minutes(10),
                ends: None,
                references: vec![],
            }],
        }
    }
    fn earthquake_snapshot() -> EarthquakeSnapshot {
        let now = Utc::now();
        EarthquakeSnapshot {
            fetched_at: now,
            generated_at: now,
            earthquakes: vec![earthquakes::Earthquake {
                id: "test-event".into(),
                magnitude: 6.7,
                place: "Central Mid-Atlantic Ridge".into(),
                at: now - chrono::Duration::hours(1),
                latitude: 1.0,
                longitude: -25.0,
                depth_km: Some(10.0),
            }],
        }
    }
    #[test]
    fn ordinary_feeds_have_independent_budgets_and_disabled_feeds_do_not_poll() {
        let mut runtime = event_runtime(&["nws_alerts", "home_weather", "earthquakes"]);
        assert!(matches!(
            runtime.begin_refresh(),
            Some(RefreshRequest::Alerts(_))
        ));
        assert!(runtime.begin_refresh().is_none());
        let now = Utc::now().timestamp_millis();
        runtime.finish_refresh(RefreshResult::Alerts(Err(ProviderError {
            message: "test rate limit".into(),
            retry_after_seconds: Some(7200),
        })));
        assert!(runtime.alerts_budget.next_attempt_ms >= now + 7_200_000);
        assert!(matches!(
            runtime.begin_refresh(),
            Some(RefreshRequest::Weather(_))
        ));
        runtime.finish_refresh(RefreshResult::Weather(Err("test unavailable".into())));
        assert!(matches!(
            runtime.begin_refresh(),
            Some(RefreshRequest::Earthquakes)
        ));
        runtime.finish_refresh(RefreshResult::Earthquakes(Ok(earthquake_snapshot())));
        assert!(runtime.begin_refresh().is_none());
        for key in ["budget:alerts", "budget:weather", "budget:earthquakes"] {
            assert_eq!(
                runtime
                    .store
                    .get::<Budget>(key)
                    .unwrap()
                    .unwrap()
                    .attempts
                    .len(),
                1
            );
        }
        runtime
            .control("toggle", Some("nws_alerts"), Some(false))
            .unwrap();
        runtime
            .control("toggle", Some("earthquakes"), Some(false))
            .unwrap();
        runtime.alerts_budget.next_attempt_ms = 0;
        runtime.earthquakes_budget.next_attempt_ms = 0;
        assert!(runtime.begin_refresh().is_none());
        assert_eq!(
            inventory_channel(&runtime.control_state(), "nws_alerts")["status"],
            "Off"
        );
    }
    #[test]
    fn global_earthquake_download_does_not_wait_for_location_lookup() {
        let mut runtime = event_runtime(&["earthquakes"]);
        runtime.location = None;
        runtime.config.location.postal_code.clear();
        runtime.compose(runtime.now()).unwrap();
        assert!(matches!(
            runtime.begin_refresh(),
            Some(RefreshRequest::Earthquakes)
        ));
        runtime.finish_refresh(RefreshResult::Earthquakes(Ok(earthquake_snapshot())));
        assert!(!runtime.available.contains(&"earthquakes".to_string()));
        assert_eq!(
            inventory_channel(&runtime.control_state(), "earthquakes")["status"],
            "Waiting for location"
        );
    }
    #[test]
    fn alerts_are_ordinary_and_empty_stale_or_wrong_location_data_skips() {
        let mut runtime = event_runtime(&["nws_alerts"]);
        runtime.finish_refresh(RefreshResult::Alerts(Ok(alert_snapshot())));
        let frame = runtime.ready().frame.unwrap();
        assert_eq!(frame.channel_id, "nws_alerts");
        assert_eq!(frame.kind, "ordinary");
        assert_test_board_bounds(&frame);
        let payload = serde_json::to_string(&runtime.snapshot()).unwrap();
        assert!(payload.contains("TORNADO WARNING"));
        assert!(
            !payload.contains("02108") && !payload.contains("42.36") && !payload.contains("-71.06")
        );
        assert!(runtime.acknowledge(frame.sequence));
        assert!(runtime.scheduler.history().is_empty());
        runtime.control("pause", None, None).unwrap();
        let mut empty = alert_snapshot();
        empty.alerts.clear();
        runtime.finish_refresh(RefreshResult::Alerts(Ok(empty)));
        runtime.tick();
        assert_eq!(runtime.snapshot().frame.unwrap().channel_id, "fallback");
        assert_eq!(
            inventory_channel(&runtime.control_state(), "nws_alerts")["status"],
            "No active alerts"
        );
        runtime.alerts.as_mut().unwrap().fetched_at -= chrono::Duration::minutes(16);
        runtime.compose(runtime.now()).unwrap();
        assert_eq!(
            inventory_channel(&runtime.control_state(), "nws_alerts")["status"],
            "Waiting for data"
        );
        runtime.alerts = Some(alert_snapshot());
        runtime.config.location.postal_code = "10001".into();
        runtime.location = Some(cached_location("10001"));
        runtime.compose(runtime.now()).unwrap();
        assert!(!runtime.available.contains(&"nws_alerts".to_string()));
        assert_eq!(
            inventory_channel(&runtime.control_state(), "nws_alerts")["status"],
            "Waiting for data"
        );
    }
    #[test]
    fn new_feed_caches_budgets_and_earthquake_rotation_survive_restart() {
        let path = temporary_database();
        let mut config = test_config();
        config.database = path.clone();
        config.location.postal_code = "02108".into();
        config
            .channels
            .retain(|channel| channel.id == "earthquakes");
        config.interrupts.aircraft = false;
        Store::open(&path)
            .unwrap()
            .put("location", &cached_location("02108"))
            .unwrap();
        let mut runtime = Runtime::open(config.clone()).unwrap();
        assert!(matches!(
            runtime.begin_refresh(),
            Some(RefreshRequest::Earthquakes)
        ));
        runtime.finish_refresh(RefreshResult::Earthquakes(Ok(earthquake_snapshot())));
        runtime.finish_refresh(RefreshResult::Alerts(Ok(alert_snapshot())));
        let frame = runtime.ready().frame.unwrap();
        assert_eq!(frame.channel_id, "earthquakes");
        assert_test_board_bounds(&frame);
        assert!(runtime.acknowledge(frame.sequence));
        let saved = runtime.scheduler.ordinary_history().to_vec();
        assert_eq!(saved.len(), 1);
        drop(runtime);
        let mut restored = Runtime::open(config).unwrap();
        assert!(restored.alerts.is_some() && restored.earthquakes.is_some());
        assert_eq!(restored.earthquakes_budget.attempts.len(), 1);
        assert!(restored.begin_refresh().is_none());
        assert_eq!(restored.scheduler.ordinary_history().len(), 1);
        assert_eq!(restored.ready().frame.unwrap().channel_id, "fallback");
        drop(restored);
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_file(path.with_extension("routes.sqlite3")).unwrap();
    }
    #[test]
    fn new_feed_failure_keeps_only_still_usable_cached_content() {
        let mut runtime = event_runtime(&["nws_alerts", "earthquakes"]);
        runtime.finish_refresh(RefreshResult::Alerts(Ok(alert_snapshot())));
        runtime.finish_refresh(RefreshResult::Earthquakes(Ok(earthquake_snapshot())));
        runtime.finish_refresh(RefreshResult::Alerts(Err("offline".into())));
        runtime.finish_refresh(RefreshResult::Earthquakes(Err("offline".into())));
        assert!(runtime.available.contains(&"nws_alerts".to_string()));
        assert!(runtime.available.contains(&"earthquakes".to_string()));
        runtime.alerts.as_mut().unwrap().fetched_at -= chrono::Duration::minutes(16);
        runtime.earthquakes.as_mut().unwrap().generated_at -= chrono::Duration::hours(2);
        runtime.compose(runtime.now()).unwrap();
        assert!(!runtime.available.contains(&"nws_alerts".to_string()));
        assert!(!runtime.available.contains(&"earthquakes".to_string()));
        assert_eq!(
            inventory_channel(&runtime.control_state(), "earthquakes")["status"],
            "Waiting for data"
        );
    }
    #[test]
    fn default_history_day_waits_for_the_configured_location() {
        let mut runtime = live_runtime();
        runtime.config.location.postal_code = "02108".into();
        assert!(runtime.control_state()["historyDate"].is_null());
        runtime.location = Some(cached_location("10001"));
        assert!(runtime.control_state()["historyDate"].is_null());
        runtime.location = Some(cached_location("02108"));
        let local_day = Utc::now()
            .with_timezone(&chrono_tz::America::New_York)
            .format("%Y-%m-%d")
            .to_string();
        assert_eq!(runtime.control_state()["historyDate"], local_day);
    }
    fn inventory_channel(state: &serde_json::Value, id: &str) -> serde_json::Value {
        state["channels"]
            .as_array()
            .unwrap()
            .iter()
            .find(|channel| channel["id"] == id)
            .unwrap()
            .clone()
    }
    #[test]
    fn inventory_preserves_configured_order_and_derives_capabilities_and_sources() {
        let mut config = test_config();
        config.channels.retain(|channel| {
            [
                "word_of_day",
                "date_math",
                "science_history",
                "city_weather",
            ]
            .contains(&channel.id.as_str())
        });
        config.channels.reverse();
        let expected: Vec<_> = config
            .channels
            .iter()
            .map(|channel| channel.id.clone())
            .chain(["aircraft".into(), "space".into()])
            .collect();
        let runtime = Runtime::open(config).unwrap();
        let state = runtime.control_state();
        let ids: Vec<_> = state["channels"]
            .as_array()
            .unwrap()
            .iter()
            .map(|channel| channel["id"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(ids, expected);
        assert_eq!(
            inventory_channel(&state, "word_of_day")["name"],
            registry::find("word_of_day").unwrap().name
        );
        assert_eq!(
            inventory_channel(&state, "word_of_day")["status"],
            "Waiting for location"
        );
        assert_eq!(
            inventory_channel(&state, "city_weather")["status"],
            "Not implemented"
        );
        assert_eq!(
            inventory_channel(&state, "city_weather")["capabilities"]["toggle"],
            false
        );
        assert_eq!(
            inventory_channel(&state, "aircraft")["capabilities"]["history"],
            true
        );
        assert_eq!(
            inventory_channel(&state, "space")["capabilities"]["testAction"],
            "test_space"
        );
        assert_eq!(
            inventory_channel(&state, "space")["capabilities"]["toggle"],
            false
        );
        assert!(!state["providers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|provider| provider["name"] == "Open-Meteo"));
    }
    #[test]
    fn inventory_distinguishes_ready_content_empty_packs_and_wrong_location() {
        let mut runtime = live_runtime();
        runtime.config.location.postal_code = "02108".into();
        runtime.location = Some(cached_location("10001"));
        runtime.compose(runtime.now()).unwrap();
        assert!(runtime.available.is_empty());
        assert_eq!(
            inventory_channel(&runtime.control_state(), "word_of_day")["status"],
            "Waiting for location"
        );
        runtime.finish_refresh(RefreshResult::Location(Ok(cached_location("02108"))));
        let state = runtime.control_state();
        assert_eq!(inventory_channel(&state, "word_of_day")["status"], "Ready");
        assert_eq!(
            inventory_channel(&state, "home_weather")["status"],
            "Waiting for data"
        );
        assert_eq!(
            inventory_channel(&state, "science_history")["status"],
            "No content for today"
        );
        runtime
            .control("toggle", Some("word_of_day"), Some(false))
            .unwrap();
        let word = inventory_channel(&runtime.control_state(), "word_of_day");
        assert_eq!(word["status"], "Off");
        assert_eq!(word["available"], true);
    }
    #[test]
    fn disabling_aircraft_invalidates_pending_results_and_preserves_history_access() {
        let mut runtime = live_runtime();
        runtime.config.location.postal_code = "02108".into();
        runtime.location = Some(cached_location("02108"));
        runtime.ready();
        assert!(runtime.begin_aircraft_refresh().is_some());
        runtime
            .control("toggle", Some("aircraft"), Some(false))
            .unwrap();
        assert!(!runtime.config.interrupts.aircraft);
        assert!(runtime.begin_aircraft_refresh().is_none());
        runtime
            .control("toggle", Some("aircraft"), Some(true))
            .unwrap();
        runtime.finish_aircraft_refresh(Ok(observed_batch(runtime.now())));
        assert!(runtime.aircraft_batch.is_none());
        assert_eq!(
            runtime
                .aircraft_history(runtime.history_date().as_deref().unwrap())
                .unwrap()
                .total_count,
            0
        );
        assert_eq!(
            inventory_channel(&runtime.control_state(), "aircraft")["capabilities"]["history"],
            true
        );
        assert!(runtime
            .control("toggle", Some("space"), Some(true))
            .is_err());
        assert!(runtime
            .control("toggle", Some("city_weather"), Some(true))
            .is_err());
    }
    #[test]
    fn unimplemented_legacy_channels_cannot_keep_an_otherwise_disabled_board_running() {
        let mut config = test_config();
        for channel in &mut config.channels {
            channel.enabled = !registry::find(&channel.id).unwrap().implemented();
        }
        let mut runtime = Runtime::open(config).unwrap();
        assert!(runtime.ready().frame.is_none());
        assert!(runtime.begin_refresh().is_none());
        assert!(runtime.begin_aircraft_refresh().is_none());
        assert!(runtime.begin_route_refresh().is_none());
        assert_eq!(
            inventory_channel(&runtime.control_state(), "city_weather")["enabled"],
            false
        );
    }
    #[test]
    fn provider_updates_notify_controls_while_the_board_is_paused() {
        let mut runtime = live_runtime();
        runtime.config.location.postal_code = "02108".into();
        runtime.ready();
        runtime.control("pause", None, None).unwrap();
        let revision = runtime.snapshot().revision;
        runtime.finish_refresh(RefreshResult::Location(Ok(cached_location("02108"))));
        assert!(runtime.tick());
        assert!(runtime.snapshot().revision > revision);
        assert_eq!(
            inventory_channel(&runtime.control_state(), "word_of_day")["status"],
            "Ready"
        );
    }
    #[test]
    fn availability_changes_notify_paused_controls_and_local_channels_never_request_a_fetch() {
        let mut runtime = live_runtime();
        runtime.config.location.postal_code = "02108".into();
        runtime.location = Some(cached_location("02108"));
        runtime.compose(runtime.now()).unwrap();
        runtime.ready();
        runtime.control("pause", None, None).unwrap();
        runtime.tick();
        runtime.available.retain(|id| id != "date_math");
        let state = inventory_channel(&runtime.control_state(), "date_math");
        assert_eq!(state["status"], "No content for today");
        assert!(!state["detail"].as_str().unwrap().contains("fetch"));
        runtime.date = "2000-01-01".into();
        runtime.available.clear();
        runtime.next_composition = runtime.now();
        let revision = runtime.snapshot().revision;
        assert!(runtime.tick());
        assert!(runtime.snapshot().revision > revision);
        assert_eq!(
            inventory_channel(&runtime.control_state(), "word_of_day")["status"],
            "Ready"
        );
    }
    fn metadata(now: i64) -> RouteCacheMetadata {
        RouteCacheMetadata {
            release_id: 1,
            release_tag: "test".into(),
            published_at_ms: now,
            fetched_at_ms: now,
            checked_at_ms: now,
            route_count: 1,
            airport_count: 2,
        }
    }
    #[test]
    fn route_downloads_reserve_all_three_requests_across_restart() {
        let path = temporary_database();
        let config = Config {
            database: path.clone(),
            ..test_config()
        };
        let mut first = Runtime::open(config.clone()).unwrap();
        let mut second = Runtime::open(config.clone()).unwrap();
        first.ready();
        second.ready();
        let now = Utc::now().timestamp_millis();
        assert!(first.begin_route_refresh().is_some());
        assert!(first.begin_route_refresh().is_none());
        assert!(second.begin_route_refresh().is_none());
        assert_eq!(second.route_budget.attempts, first.route_budget.attempts);
        first.finish_route_refresh(Ok(metadata(now)));
        let saved: Budget = first.store.get("budget:vrs_routes").unwrap().unwrap();
        assert_eq!(saved.attempts.len(), 3);
        assert!(saved.next_attempt_ms >= now + 21_600_000);
        let mut reopened = Runtime::open(config).unwrap();
        reopened.ready();
        assert!(reopened.begin_route_refresh().is_none());
        reopened.config.providers.routes.max_requests_per_day = 2;
        reopened.route_budget = Budget::default();
        reopened
            .store
            .put("budget:vrs_routes", &Budget::default())
            .unwrap();
        assert!(reopened.begin_route_refresh().is_none());
        assert!(reopened.route_budget.attempts.is_empty());
        drop(first);
        drop(second);
        drop(reopened);
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_file(path.with_extension("routes.sqlite3")).unwrap();
    }
    #[test]
    fn route_results_cannot_restore_aircraft_discarded_by_pause() {
        let mut runtime = live_runtime();
        let first = runtime.ready().frame.unwrap();
        runtime.acknowledge(first.sequence);
        runtime.aircraft_batch = Some(route_batch(runtime.now()));
        runtime.publish_aircraft();
        runtime.control("pause", None, None).unwrap();
        runtime.finish_route_refresh(Ok(metadata(Utc::now().timestamp_millis())));
        assert!(runtime.aircraft_batch.is_none());
        runtime.control("resume", None, None).unwrap();
        runtime.tick();
        assert_eq!(runtime.snapshot().frame.unwrap().kind, "ordinary");
        assert!(runtime.scheduler.history().is_empty());
    }
    #[test]
    fn late_aircraft_results_do_not_repopulate_after_resume_or_reconnect() {
        for reconnect in [false, true] {
            let mut runtime = live_runtime();
            runtime.config.location.postal_code = "02108".into();
            runtime.location = Some(cached_location("02108"));
            let first = runtime.ready().frame.unwrap();
            runtime.acknowledge(first.sequence);
            assert!(runtime.begin_aircraft_refresh().is_some());
            if reconnect {
                runtime.ready();
            } else {
                runtime.control("pause", None, None).unwrap();
                runtime.control("resume", None, None).unwrap();
            }
            assert!(runtime.begin_aircraft_refresh().is_none());
            runtime.finish_aircraft_refresh(Ok(route_batch(runtime.now())));
            assert!(runtime.aircraft_batch.is_none());
            runtime.tick();
            assert_eq!(runtime.snapshot().frame.unwrap().kind, "ordinary");
            assert!(runtime.scheduler.history().is_empty());
            assert_eq!(runtime.aircraft_budget.attempts.len(), 1);
        }
    }
    #[test]
    fn route_failures_preserve_cache_metadata_and_respect_retry_after() {
        let mut runtime = live_runtime();
        let now = Utc::now().timestamp_millis();
        runtime.route_metadata = Some(metadata(now));
        runtime.finish_route_refresh(Err(ProviderError {
            message: "rate limited".into(),
            retry_after_seconds: Some(86_400),
        }));
        assert!(runtime.route_budget.next_attempt_ms >= now + 86_400_000);
        assert_eq!(runtime.route_metadata, Some(metadata(now)));
        assert!(runtime.begin_route_refresh().is_none());
    }
    fn observed_batch(now: i64) -> AircraftBatch {
        let mut batch = route_batch(now);
        batch.events[0].aircraft = Some(crate::aircraft_history::AircraftObservation {
            event_id: "abcdef".into(),
            observed_at_ms: now,
            timezone: "America/New_York".into(),
            callsign: Some("TEST123".into()),
            registration: Some("N12345".into()),
            aircraft_type: Some("B738".into()),
            source: Some("adsb_icao".into()),
            category: Some("A3".into()),
            latitude: 42.36,
            longitude: -71.06,
            distance_nm: 5.25,
            altitude_ft: Some(30_000.0),
            altitude_datum: Some("BARO".into()),
            groundspeed_knots: Some(450.25),
            track_degrees: Some(270.5),
            listed_route: None,
        });
        batch
    }
    #[test]
    fn all_candidates_are_archived_even_when_display_quota_is_zero() {
        let mut config = test_config();
        config.interrupts.policy.aircraft_limit = 0;
        let mut runtime = Runtime::open(config).unwrap();
        runtime.config.location.postal_code = "02108".into();
        runtime.location = Some(cached_location("02108"));
        runtime.ready();
        assert!(runtime.begin_aircraft_refresh().is_some());
        runtime.finish_aircraft_refresh(Ok(observed_batch(runtime.now())));
        let history = runtime
            .aircraft_history(runtime.history_date().as_deref().unwrap())
            .unwrap();
        assert_eq!(
            (
                history.total_count,
                history.shown_count,
                history.not_shown_count
            ),
            (1, 0, 1)
        );
        runtime.tick();
        assert_eq!(runtime.snapshot().frame.unwrap().kind, "ordinary");
    }
    #[test]
    fn history_marks_only_valid_first_ack_and_keeps_the_displayed_snapshot() {
        let mut runtime = live_runtime();
        runtime.config.location.postal_code = "02108".into();
        runtime.location = Some(cached_location("02108"));
        let first = runtime.ready().frame.unwrap();
        runtime.acknowledge(first.sequence);
        let now = runtime.now();
        runtime.aircraft_batch = Some(observed_batch(now));
        runtime.publish_aircraft();
        runtime.tick();
        let frame = runtime.snapshot().frame.unwrap();
        assert_eq!(frame.kind, "aircraft");
        let mut newer = observed_batch(now + 1000);
        newer.events[0].aircraft.as_mut().unwrap().altitude_ft = Some(31_000.0);
        runtime.aircraft_batch = Some(newer);
        runtime.publish_aircraft();
        assert!(!runtime.acknowledge(frame.sequence + 100));
        assert_eq!(
            runtime
                .aircraft_history(runtime.history_date().as_deref().unwrap())
                .unwrap()
                .shown_count,
            0
        );
        assert!(runtime.acknowledge(frame.sequence));
        assert!(!runtime.acknowledge(frame.sequence));
        let history = runtime
            .aircraft_history(runtime.history_date().as_deref().unwrap())
            .unwrap();
        assert_eq!(history.shown_count, 1);
        assert_eq!(history.entries[0].observation.altitude_ft, Some(31_000.0));
        assert_eq!(
            history.entries[0]
                .shown_observation
                .as_ref()
                .unwrap()
                .altitude_ft,
            Some(30_000.0)
        );
        assert_eq!(
            history.entries[0].shown_card.as_ref().unwrap().parts[0],
            frame.message
        );
    }
    #[test]
    fn daily_json_export_is_atomic_and_rejects_path_traversal() {
        let path = temporary_database();
        let mut runtime = Runtime::open(Config {
            database: path.clone(),
            ..test_config()
        })
        .unwrap();
        runtime.config.location.postal_code = "02108".into();
        runtime.location = Some(cached_location("02108"));
        runtime.aircraft_batch = Some(observed_batch(runtime.now()));
        runtime.publish_aircraft();
        let date = runtime.history_date().unwrap();
        let exported = runtime.export_aircraft_history(&date).unwrap();
        assert!(exported.is_absolute());
        let history: DailyAircraftHistory =
            serde_json::from_slice(&std::fs::read(&exported).unwrap()).unwrap();
        assert_eq!(history.total_count, 1);
        runtime.export_aircraft_history(&date).unwrap();
        assert!(runtime.export_aircraft_history("../../bad").is_err());
        drop(runtime);
        std::fs::remove_file(exported).unwrap();
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_file(path.with_extension("routes.sqlite3")).unwrap();
    }
    fn assert_test_board_bounds(frame: &Presentation) {
        assert!(frame.message.lines.len() <= 6);
        assert!(frame
            .message
            .lines
            .iter()
            .all(|line| line.graphemes(true).count() <= 22));
    }
    #[test]
    fn manual_controls_navigate_while_preserving_pause_in_board_snapshots() {
        let mut runtime = Runtime::open(Config {
            demo: true,
            ..test_config()
        })
        .unwrap();
        let first = runtime.ready().frame.unwrap();
        assert_eq!(first.channel_id, "home_weather");
        assert!(runtime.acknowledge(first.sequence));
        runtime.control("pause", None, None).unwrap();
        let paused_revision = runtime.snapshot().revision;
        runtime.control("previous", None, None).unwrap();
        let previous = runtime.snapshot();
        assert!(previous.paused);
        assert!(previous.revision > paused_revision);
        assert_eq!(previous.frame.as_ref().unwrap().channel_id, "date_math");
        assert!(runtime.acknowledge(previous.frame.unwrap().sequence));
        runtime.control("next", None, None).unwrap();
        let next = runtime.snapshot();
        assert!(next.paused);
        assert!(next.revision > previous.revision);
        assert_eq!(next.frame.as_ref().unwrap().channel_id, "home_weather");
        assert!(runtime.acknowledge(next.frame.unwrap().sequence));
        runtime.control("resume", None, None).unwrap();
        assert!(!runtime.snapshot().paused);
        assert!(runtime.snapshot().revision > next.revision);
    }
    #[test]
    fn pause_drops_in_flight_aircraft_results_and_blocks_test_interrupts() {
        let mut runtime = live_runtime();
        runtime.config.location.postal_code = "02108".into();
        runtime.location = Some(cached_location("02108"));
        let first = runtime.ready().frame.unwrap();
        assert!(runtime.acknowledge(first.sequence));
        assert!(runtime.begin_aircraft_refresh().is_some());
        runtime.control("pause", None, None).unwrap();
        let now = runtime.now();
        runtime.finish_aircraft_refresh(Ok(AircraftBatch {
            route_queries: vec![],
            events: vec![crate::model::Interrupt {
                aircraft: None,
                kind: InterruptKind::Aircraft,
                event_id: "arrived-while-paused".into(),
                valid_until_ms: now + 120_000,
                score: 1,
                event_at_ms: now,
                card: demo_card("aircraft", "TEST", ""),
            }],
        }));
        assert!(runtime.begin_aircraft_refresh().is_none());
        assert!(runtime.control("test_aircraft", None, None).is_err());
        assert!(runtime.control("test_space", None, None).is_err());
        runtime.tick();
        assert!(runtime.snapshot().paused);
        assert_eq!(runtime.snapshot().frame.unwrap().kind, "ordinary");
        runtime.control("resume", None, None).unwrap();
        runtime.tick();
        assert_eq!(runtime.snapshot().frame.unwrap().kind, "ordinary");
        assert!(runtime.scheduler.history().is_empty());
        let saved: Budget = runtime.store.get("budget:aircraft").unwrap().unwrap();
        assert_eq!(saved.attempts.len(), 1);
    }
    #[test]
    fn reconnect_and_sleep_recovery_keep_the_board_paused() {
        let mut runtime = Runtime::open(Config {
            demo: true,
            ..test_config()
        })
        .unwrap();
        let first = runtime.ready().frame.unwrap();
        assert!(runtime.acknowledge(first.sequence));
        runtime.control("pause", None, None).unwrap();
        let reconnected = runtime.ready();
        assert!(reconnected.paused);
        let frame = reconnected.frame.unwrap();
        assert!(frame.sequence > first.sequence);
        assert_eq!(frame.kind, "ordinary");
        assert!(runtime.acknowledge(frame.sequence));
        runtime.last_tick = runtime.now() - 61_000;
        assert!(runtime.tick());
        let recovered = runtime.snapshot();
        assert!(recovered.paused);
        assert!(recovered.frame.as_ref().unwrap().sequence > frame.sequence);
        assert_eq!(recovered.frame.as_ref().unwrap().kind, "ordinary");
        assert!(runtime.acknowledge(recovered.frame.unwrap().sequence));
        assert!(runtime.control("test_aircraft", None, None).is_err());
        assert!(runtime.control("test_space", None, None).is_err());
    }
    #[test]
    fn worst_case_weather_fits_one_six_by_twenty_two_page_without_losing_words() {
        use crate::providers::{CurrentWeather, HourlyWeather};
        let mut runtime = live_runtime();
        for channel in &mut runtime.config.channels {
            channel.enabled = channel.id == "home_weather";
        }
        let now = Utc::now();
        runtime.config.location.postal_code = "02108".into();
        runtime.location = Some(cached_location("02108"));
        runtime.weather = Some(WeatherSnapshot {
            fetched_at: now,
            observed_at: Some(now),
            current: Some(CurrentWeather {
                temperature_c: Some(-12.),
                apparent_temperature_c: Some(-18.),
                wind_speed_mph: Some(22.),
                wind_direction_deg: Some(225.),
                weather_code: Some(99),
                is_day: Some(true),
            }),
            hourly: (1..=3)
                .map(|hour| HourlyWeather {
                    at: now + chrono::Duration::hours(hour),
                    temperature_c: Some(-10.),
                    weather_code: Some(67),
                    is_day: Some(true),
                })
                .collect(),
        });
        let source = HomeWeather
            .compose(&Context {
                alerts: None,
                earthquakes: None,
                now,
                location: runtime.location.as_ref(),
                weather: runtime.weather.as_ref(),
            })
            .unwrap();
        runtime.compose(runtime.now()).unwrap();
        let first = runtime.ready().frame.unwrap();
        assert_eq!(first.parts, 1);
        let mut shown = Vec::new();
        let mut clock = runtime.now();
        for part in 0..first.parts {
            let frame = runtime.snapshot().frame.unwrap();
            assert_test_board_bounds(&frame);
            assert_eq!(frame.part, part);
            assert_eq!(frame.channel_id, "home_weather");
            shown.extend(frame.message.lines);
            assert!(runtime.scheduler.acknowledge(frame.sequence, clock));
            clock += frame.dwell_ms as i64;
            runtime.scheduler.tick(clock);
        }
        assert_eq!(
            source.parts[0]
                .lines
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>(),
            shown.join(" ").split_whitespace().collect::<Vec<_>>()
        );
    }
    fn temporary_database() -> std::path::PathBuf {
        let directory = std::env::temp_dir().join(format!(
            "almanac-runtime-{}-{}.sqlite3",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&directory).unwrap();
        directory.join("almanac.sqlite3")
    }
    #[test]
    fn concurrent_runtimes_do_not_claim_from_stale_local_budgets() {
        let path = temporary_database();
        let mut config = Config {
            database: path.clone(),
            ..test_config()
        };
        config
            .channels
            .retain(|channel| channel.id == "home_weather");
        config.location.postal_code = "02108".into();
        Store::open(&path)
            .unwrap()
            .put("location", &cached_location("02108"))
            .unwrap();
        let mut first = Runtime::open(config.clone()).unwrap();
        let mut second = Runtime::open(config).unwrap();
        assert!(matches!(
            first.begin_refresh(),
            Some(RefreshRequest::Weather(_))
        ));
        assert!(second.begin_refresh().is_none());
        assert_eq!(
            second.weather_budget.attempts,
            first.weather_budget.attempts
        );
        first.ready();
        second.ready();
        assert!(first.begin_aircraft_refresh().is_some());
        assert!(second.begin_aircraft_refresh().is_none());
        assert_eq!(
            second.aircraft_budget.attempts,
            first.aircraft_budget.attempts
        );
        first.finish_refresh(RefreshResult::Weather(Err("test failure".into())));
        first.config.location.postal_code = "10001".into();
        second.config.location.postal_code = "10001".into();
        assert!(matches!(
            first.begin_refresh(),
            Some(RefreshRequest::Location(_))
        ));
        assert!(second.begin_refresh().is_none());
        assert_eq!(
            second.location_budget.attempts,
            first.location_budget.attempts
        );
        for key in ["budget:weather", "budget:aircraft", "budget:location"] {
            assert_eq!(
                first
                    .store
                    .get::<Budget>(key)
                    .unwrap()
                    .unwrap()
                    .attempts
                    .len(),
                1
            );
        }
        drop(first);
        drop(second);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn fresh_cached_weather_still_delays_atomic_claims() {
        let path = temporary_database();
        let mut config = Config {
            database: path.clone(),
            ..test_config()
        };
        config
            .channels
            .retain(|channel| channel.id == "home_weather");
        config.location.postal_code = "02108".into();
        let store = Store::open(&path).unwrap();
        store.put("location", &cached_location("02108")).unwrap();
        store
            .put(
                "weather:02108",
                &WeatherSnapshot {
                    fetched_at: Utc::now(),
                    observed_at: None,
                    current: None,
                    hourly: vec![],
                },
            )
            .unwrap();
        let mut runtime = Runtime::open(config).unwrap();
        assert!(runtime.begin_refresh().is_none());
        assert!(store.get::<Budget>("budget:weather").unwrap().is_none());
        drop(runtime);
        drop(store);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn changed_zip_never_starts_a_previous_locations_aircraft_request() {
        let mut runtime = live_runtime();
        runtime.config.location.postal_code = "02108".into();
        runtime.location = Some(cached_location("10001"));
        runtime.ready();
        assert!(runtime.begin_aircraft_refresh().is_none());
        assert!(
            matches!(runtime.begin_refresh(), Some(RefreshRequest::Location(zip)) if zip == "02108")
        );
        let saved: Budget = runtime.store.get("budget:location").unwrap().unwrap();
        assert_eq!(saved.attempts.len(), 1);
        assert!(runtime.begin_refresh().is_none());
    }
    #[test]
    fn provider_failure_keeps_cache_and_never_retries_faster_than_configured() {
        let mut runtime = live_runtime();
        runtime
            .config
            .channels
            .retain(|channel| channel.id == "home_weather");
        runtime.config.location.postal_code = "02108".into();
        runtime.location = Some(cached_location("02108"));
        assert!(matches!(
            runtime.begin_refresh(),
            Some(RefreshRequest::Weather(_))
        ));
        let now = Utc::now().timestamp_millis();
        runtime.finish_refresh(RefreshResult::Weather(Err(ProviderError {
            message: "rate limited".into(),
            retry_after_seconds: Some(7200),
        })));
        assert!(runtime.weather_budget.next_attempt_ms >= now + 7_200_000);
        assert!(runtime.begin_refresh().is_none());
        assert_eq!(runtime.location.unwrap().postal_code, "02108");
        let saved: Budget = runtime.store.get("budget:weather").unwrap().unwrap();
        assert_eq!(saved.attempts.len(), 1);
    }
    #[test]
    fn history_write_failure_emits_the_recovery_on_the_next_tick() {
        let mut runtime = live_runtime();
        runtime.config.location.postal_code = "02108".into();
        runtime.location = Some(cached_location("02108"));
        let first = runtime.ready().frame.unwrap();
        assert!(runtime.acknowledge(first.sequence));
        let now = runtime.now();
        runtime.scheduler.set_events(vec![crate::model::Interrupt {
            aircraft: None,
            kind: InterruptKind::Aircraft,
            event_id: "test-plane".into(),
            valid_until_ms: now + 30_000,
            score: 1,
            event_at_ms: now,
            card: demo_card("aircraft", "TEST", ""),
        }]);
        assert!(runtime.tick());
        let frame = runtime.snapshot().frame.unwrap();
        assert_eq!(frame.kind, "aircraft");
        let revision = runtime.snapshot().revision;
        runtime.store.reject_history_writes();
        assert!(runtime.acknowledge(frame.sequence));
        assert!(runtime.tick());
        assert!(runtime.snapshot().revision > revision);
        assert_eq!(runtime.snapshot().frame.unwrap().kind, "ordinary");
        assert!(!runtime.diagnostics.is_empty());
        assert_eq!(
            inventory_channel(&runtime.control_state(), "aircraft")["status"],
            "Stopped"
        );
    }
    #[test]
    fn test_aircraft_works_when_real_aircraft_queries_are_disabled() {
        let mut runtime = live_runtime();
        let now = runtime.now();
        runtime
            .scheduler
            .set_interrupt_enabled(InterruptKind::Aircraft, false, now);
        let sequence = runtime.ready().frame.unwrap().sequence;
        assert!(runtime.acknowledge(sequence));
        runtime.control("test_aircraft", None, None).unwrap();
        let frame = runtime.snapshot().frame.unwrap();
        assert_test_board_bounds(&frame);
        assert_eq!(frame.parts, 1);
        assert!(frame
            .message
            .lines
            .iter()
            .any(|line| line == "NO LIVE EVENT"));
        assert!(runtime.acknowledge(frame.sequence));
        runtime.tick();
        assert_eq!(runtime.snapshot().frame.unwrap().kind, "aircraft");
        assert!(runtime.scheduler.history().is_empty());
    }
    #[test]
    fn board_contract_never_contains_admin_location_or_cache() {
        let config = Config {
            demo: true,
            ..test_config()
        };
        let mut runtime = Runtime::open(config).unwrap();
        let board = runtime.ready();
        assert_eq!((board.display.rows, board.display.columns), (6, 22));
        assert_test_board_bounds(board.frame.as_ref().unwrap());
        assert_eq!(board.frame.as_ref().unwrap().parts, 1);
        let snapshot = serde_json::to_string(&board).unwrap();
        assert!(!snapshot.contains("postal"));
        assert!(!snapshot.contains("latitude"));
        assert!(!snapshot.contains("diagnostics"));
        assert!(!snapshot.contains("https://"));
        assert!(snapshot.contains("DEMO/TEST CONTENT"));
    }
    #[test]
    fn all_off_is_black_and_empty_live_uses_neutral_slate() {
        let mut config = Config {
            demo: true,
            ..test_config()
        };
        for c in &mut config.channels {
            c.enabled = false;
        }
        let mut runtime = Runtime::open(config).unwrap();
        assert!(runtime.ready().frame.is_none());
        let config = Config {
            database: ":memory:".into(),
            ..test_config()
        };
        let mut runtime = Runtime::open(config).unwrap();
        let frame = runtime.ready().frame.unwrap();
        assert_eq!(frame.channel_id, "fallback");
        assert_test_board_bounds(&frame);
        assert_eq!(frame.parts, 1);
        assert!(frame
            .message
            .lines
            .join(" ")
            .contains("A LITTLE CURIOSITY IN GOOD TIME"));
    }
}
