use crate::{
    aircraft_history::{
        validate_date, AircraftHistoryRecord, AircraftObservation, DailyAircraftHistory,
    },
    model::{Card, Interrupt, InterruptKind, Start},
    polling::{Budget, Policy},
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{de::DeserializeOwned, Serialize};
use std::path::Path;

pub struct Store {
    db: Connection,
}
impl Store {
    #[cfg(test)]
    pub(crate) fn reject_history_writes(&self) {
        self.db.execute_batch("CREATE TRIGGER reject_history BEFORE INSERT ON cache WHEN NEW.key='interrupt_history' BEGIN SELECT RAISE(FAIL, 'test storage failure'); END;").unwrap();
    }
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let db = Connection::open(path).map_err(|e| e.to_string())?;
        db.busy_timeout(std::time::Duration::from_secs(2))
            .map_err(|e| e.to_string())?;
        db.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS cache (key TEXT PRIMARY KEY, value TEXT NOT NULL); CREATE TABLE IF NOT EXISTS daily (channel TEXT NOT NULL, date TEXT NOT NULL, item TEXT NOT NULL, PRIMARY KEY(channel,date));").map_err(|e| e.to_string())?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS aircraft_history (
                local_date TEXT NOT NULL,
                timezone TEXT NOT NULL,
                event_id TEXT NOT NULL,
                callsign TEXT NOT NULL,
                first_seen_at_ms INTEGER NOT NULL,
                last_seen_at_ms INTEGER NOT NULL,
                observation TEXT NOT NULL,
                card TEXT NOT NULL,
                shown_at_ms INTEGER,
                shown_observation TEXT,
                shown_card TEXT,
                PRIMARY KEY(local_date, timezone, event_id, callsign),
                CHECK ((shown_at_ms IS NULL AND shown_observation IS NULL AND shown_card IS NULL)
                    OR (shown_at_ms IS NOT NULL AND shown_observation IS NOT NULL AND shown_card IS NOT NULL))
            );",
        )
        .map_err(|e| e.to_string())?;
        Ok(Self { db })
    }
    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, String> {
        let value: Option<String> = self
            .db
            .query_row("SELECT value FROM cache WHERE key=?1", [key], |r| r.get(0))
            .optional()
            .map_err(|e| e.to_string())?;
        value
            .map(|s| serde_json::from_str(&s).map_err(|e| format!("Invalid cache {key}: {e}")))
            .transpose()
    }
    pub fn put<T: Serialize>(&self, key: &str, value: &T) -> Result<(), String> {
        self.db.execute("INSERT INTO cache(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![key, serde_json::to_string(value).map_err(|e| e.to_string())?]).map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn claim_budget(
        &mut self,
        key: &str,
        now_ms: i64,
        policy: &Policy,
    ) -> Result<(Budget, bool), String> {
        self.update_budget(key, |budget| budget.try_claim(now_ms, policy))
    }
    /// Reserve a whole metadata refresh before any network work begins, or nothing.
    pub fn claim_budget_requests(
        &mut self,
        key: &str,
        now_ms: i64,
        policy: &Policy,
        requested: usize,
    ) -> Result<(Budget, usize), String> {
        self.update_budget(key, |budget| {
            if requested == 0 || !budget.try_claim(now_ms, policy) {
                return 0;
            }
            let available = policy.max_requests_per_day - budget.attempts.len() + 1;
            if requested > available {
                budget.attempts.pop();
                if requested <= policy.max_requests_per_day {
                    let needed = requested - available;
                    budget.attempts.sort_unstable();
                    budget.next_attempt_ms = budget
                        .next_attempt_ms
                        .max(budget.attempts[needed - 1].saturating_add(86_400_000));
                }
                return 0;
            }
            budget
                .attempts
                .extend(std::iter::repeat_n(now_ms, requested - 1));
            requested
        })
    }
    pub fn save_budget_result(&mut self, key: &str, result: &Budget) -> Result<(), String> {
        self.update_budget(key, |budget| {
            // A suspended process may finish after another process has claimed a request.
            // Keep all persisted claims and never shorten another response's backoff.
            budget.next_attempt_ms = budget.next_attempt_ms.max(result.next_attempt_ms);
            budget.failures = if budget.attempts == result.attempts {
                result.failures
            } else {
                budget.failures.max(result.failures)
            };
        })
        .map(|_| ())
    }
    fn update_budget<T>(
        &mut self,
        key: &str,
        update: impl FnOnce(&mut Budget) -> T,
    ) -> Result<(Budget, T), String> {
        let transaction = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let value: Option<String> = transaction
            .query_row("SELECT value FROM cache WHERE key=?1", [key], |r| r.get(0))
            .optional()
            .map_err(|e| e.to_string())?;
        let mut budget: Budget = value
            .map(|value| {
                serde_json::from_str(&value).map_err(|e| format!("Invalid cache {key}: {e}"))
            })
            .transpose()?
            .unwrap_or_default();
        let result = update(&mut budget);
        transaction.execute("INSERT INTO cache(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", params![key, serde_json::to_string(&budget).map_err(|e| e.to_string())?]).map_err(|e| e.to_string())?;
        transaction.commit().map_err(|e| e.to_string())?;
        Ok((budget, result))
    }
    pub fn history(&self) -> Result<Vec<Start>, String> {
        Ok(self.get("interrupt_history")?.unwrap_or_default())
    }
    pub fn save_history(&self, history: &[Start]) -> Result<(), String> {
        self.put("interrupt_history", &history)
    }
    /// Archive every qualifying observation independently of display quotas and deduplication.
    pub fn record_aircraft(&mut self, events: &[Interrupt]) -> Result<(), String> {
        let transaction = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        for event in events {
            let Some(observation) = &event.aircraft else {
                continue;
            };
            if event.kind != InterruptKind::Aircraft
                || event.event_id != observation.event_id
                || event.event_at_ms != observation.observed_at_ms
            {
                return Err("Aircraft history metadata does not match its event.".into());
            }
            Self::record_observation(&transaction, observation, &event.card, true)?;
        }
        transaction.commit().map_err(|e| e.to_string())
    }
    fn record_observation(
        db: &Connection,
        observation: &AircraftObservation,
        card: &Card,
        refresh_equal_time: bool,
    ) -> Result<(), String> {
        let date = observation.local_date()?;
        db.execute(
            "INSERT INTO aircraft_history
                (local_date, timezone, event_id, callsign, first_seen_at_ms, last_seen_at_ms, observation, card)
             VALUES (?1,?2,?3,?4,?5,?5,?6,?7)
             ON CONFLICT(local_date, timezone, event_id, callsign) DO UPDATE SET
                last_seen_at_ms=excluded.last_seen_at_ms,
                observation=excluded.observation,
                card=excluded.card
             WHERE excluded.last_seen_at_ms > aircraft_history.last_seen_at_ms
                OR (?8 AND excluded.last_seen_at_ms = aircraft_history.last_seen_at_ms)",
            params![
                date,
                observation.timezone,
                observation.event_id,
                observation.callsign.as_deref().unwrap_or(""),
                observation.observed_at_ms,
                serde_json::to_string(observation).map_err(|e| e.to_string())?,
                serde_json::to_string(card).map_err(|e| e.to_string())?,
                refresh_equal_time,
            ],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }
    /// Save the actual first acknowledged observation, even if a newer poll is already archived.
    pub fn mark_aircraft_shown(
        &mut self,
        observation: &AircraftObservation,
        card: &Card,
        shown_at_ms: i64,
    ) -> Result<(), String> {
        if chrono::DateTime::from_timestamp_millis(shown_at_ms).is_none() {
            return Err("Invalid aircraft display time.".into());
        }
        let date = observation.local_date()?;
        let transaction = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        Self::record_observation(&transaction, observation, card, false)?;
        transaction
            .execute(
                "UPDATE aircraft_history SET shown_at_ms=?1, shown_observation=?2, shown_card=?3
                 WHERE local_date=?4 AND timezone=?5 AND event_id=?6 AND callsign=?7
                    AND shown_at_ms IS NULL",
                params![
                    shown_at_ms,
                    serde_json::to_string(observation).map_err(|e| e.to_string())?,
                    serde_json::to_string(card).map_err(|e| e.to_string())?,
                    date,
                    observation.timezone,
                    observation.event_id,
                    observation.callsign.as_deref().unwrap_or(""),
                ],
            )
            .map_err(|e| e.to_string())?;
        transaction.commit().map_err(|e| e.to_string())
    }
    pub fn aircraft_history(&self, date: &str) -> Result<DailyAircraftHistory, String> {
        validate_date(date)?;
        let mut query = self
            .db
            .prepare(
                "SELECT first_seen_at_ms, last_seen_at_ms, observation, card,
                    shown_at_ms, shown_observation, shown_card
                 FROM aircraft_history WHERE local_date=?1
                 ORDER BY first_seen_at_ms, timezone, event_id, callsign",
            )
            .map_err(|e| e.to_string())?;
        let rows = query
            .query_map([date], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<String>>(6)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut entries = Vec::new();
        for row in rows {
            let (
                first_seen_at_ms,
                last_seen_at_ms,
                observation,
                card,
                shown_at_ms,
                shown_observation,
                shown_card,
            ) = row.map_err(|e| e.to_string())?;
            let parse_error = |e| format!("Invalid aircraft history: {e}");
            entries.push(AircraftHistoryRecord {
                first_seen_at_ms,
                last_seen_at_ms,
                observation: serde_json::from_str(&observation).map_err(parse_error)?,
                card: serde_json::from_str(&card).map_err(parse_error)?,
                shown_at_ms,
                shown_observation: shown_observation
                    .map(|value| serde_json::from_str(&value).map_err(parse_error))
                    .transpose()?,
                shown_card: shown_card
                    .map(|value| serde_json::from_str(&value).map_err(parse_error))
                    .transpose()?,
            });
        }
        let total_count = entries.len();
        let shown_count = entries
            .iter()
            .filter(|entry| entry.shown_at_ms.is_some())
            .count();
        Ok(DailyAircraftHistory {
            format_version: 1,
            date: date.into(),
            entries,
            total_count,
            shown_count,
            not_shown_count: total_count - shown_count,
        })
    }
    pub fn daily(&self, channel: &str, date: &str) -> Result<Option<String>, String> {
        self.db
            .query_row(
                "SELECT item FROM daily WHERE channel=?1 AND date=?2",
                params![channel, date],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())
    }
    pub fn recent(&self, channel: &str, since: &str) -> Result<Vec<String>, String> {
        let mut q = self
            .db
            .prepare("SELECT item FROM daily WHERE channel=?1 AND date>=?2 ORDER BY date DESC")
            .map_err(|e| e.to_string())?;
        let rows = q
            .query_map(params![channel, since], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }
    pub fn pin(&self, channel: &str, date: &str, item: &str) -> Result<(), String> {
        self.db.execute("INSERT INTO daily(channel,date,item) VALUES(?1,?2,?3) ON CONFLICT(channel,date) DO UPDATE SET item=excluded.item", params![channel,date,item]).map_err(|e| e.to_string())?;
        self.db
            .execute(
                "DELETE FROM daily WHERE date < date(?1,'-400 days')",
                [date],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Message;

    fn at(timestamp: &str) -> i64 {
        chrono::DateTime::parse_from_rfc3339(timestamp)
            .unwrap()
            .timestamp_millis()
    }

    fn aircraft(timestamp: &str, callsign: Option<&str>) -> Interrupt {
        let observed_at_ms = at(timestamp);
        Interrupt {
            kind: InterruptKind::Aircraft,
            event_id: "abcd12".into(),
            valid_until_ms: observed_at_ms + 900_000,
            score: 1,
            event_at_ms: observed_at_ms,
            card: Card {
                channel_id: "aircraft".into(),
                item_id: "aircraft:abcd12".into(),
                parts: vec![Message {
                    id: "aircraft:abcd12".into(),
                    lines: vec![format!("CALL {}", callsign.unwrap_or("UNKNOWN"))],
                    cells: vec![],
                }],
                dwell_ms: 45_000,
                valid_on: None,
                valid_until_ms: None,
            },
            aircraft: Some(AircraftObservation {
                event_id: "abcd12".into(),
                observed_at_ms,
                timezone: "America/New_York".into(),
                callsign: callsign.map(str::to_owned),
                registration: Some("N123AB".into()),
                aircraft_type: Some("C172".into()),
                source: Some("adsb_icao".into()),
                category: Some("A1".into()),
                latitude: 42.36,
                longitude: -71.05,
                distance_nm: 6.123,
                altitude_ft: Some(3210.5),
                altitude_datum: Some("BARO".into()),
                groundspeed_knots: Some(87.125),
                track_degrees: Some(91.25),
                listed_route: None,
            }),
        }
    }

    #[test]
    fn aircraft_archive_upserts_newer_polls_and_keeps_callsigns_distinct() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let first = aircraft("2026-10-12T14:00:00Z", Some("TEST1"));
        let mut newer = aircraft("2026-10-12T14:01:00Z", Some("TEST1"));
        newer.aircraft.as_mut().unwrap().altitude_ft = Some(4201.75);
        newer.card.parts[0].lines.push("NEW OBSERVATION".into());
        let changed = aircraft("2026-10-12T14:02:00Z", Some("TEST2"));
        let anonymous = aircraft("2026-10-12T14:03:00Z", None);
        let mut synthetic = first.clone();
        synthetic.aircraft = None;
        store.record_aircraft(&[first.clone(), synthetic]).unwrap();
        store
            .record_aircraft(&[newer.clone(), changed, anonymous.clone()])
            .unwrap();
        store.record_aircraft(&[first.clone(), anonymous]).unwrap();
        let history = store.aircraft_history("2026-10-12").unwrap();
        assert_eq!(
            (
                history.total_count,
                history.shown_count,
                history.not_shown_count
            ),
            (3, 0, 3)
        );
        assert_eq!(history.entries[0].first_seen_at_ms, first.event_at_ms);
        assert_eq!(history.entries[0].last_seen_at_ms, newer.event_at_ms);
        assert_eq!(history.entries[0].observation, newer.aircraft.unwrap());
        assert_eq!(history.entries[0].card, newer.card);
        assert_eq!(
            history.entries[1].observation.callsign.as_deref(),
            Some("TEST2")
        );
        assert!(history.entries[2].observation.callsign.is_none());
    }

    #[test]
    fn aircraft_archive_uses_observer_dates_across_midnight_and_dst() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let before_utc_midnight = aircraft("2026-03-08T23:59:00Z", Some("TEST1"));
        let after_utc_midnight = aircraft("2026-03-09T00:01:00Z", Some("TEST1"));
        let before_local_midnight = aircraft("2026-03-09T03:59:00Z", Some("TEST1"));
        let after_local_midnight = aircraft("2026-03-09T04:00:00Z", Some("TEST1"));
        store
            .record_aircraft(&[
                before_utc_midnight.clone(),
                after_utc_midnight,
                before_local_midnight.clone(),
                after_local_midnight.clone(),
            ])
            .unwrap();
        let march_eighth = store.aircraft_history("2026-03-08").unwrap();
        assert_eq!(march_eighth.total_count, 1);
        assert_eq!(
            march_eighth.entries[0].first_seen_at_ms,
            before_utc_midnight.event_at_ms
        );
        assert_eq!(
            march_eighth.entries[0].last_seen_at_ms,
            before_local_midnight.event_at_ms
        );
        assert_eq!(
            store.aircraft_history("2026-03-09").unwrap().entries[0].first_seen_at_ms,
            after_local_midnight.event_at_ms
        );

        let spring_before = aircraft("2026-03-08T06:59:00Z", Some("SPRING"));
        let spring_after = aircraft("2026-03-08T07:01:00Z", Some("SPRING"));
        store
            .record_aircraft(&[spring_before, spring_after])
            .unwrap();
        assert_eq!(store.aircraft_history("2026-03-08").unwrap().total_count, 2);
        let autumn_first = aircraft("2026-11-01T05:30:00Z", Some("FALL"));
        let autumn_second = aircraft("2026-11-01T06:30:00Z", Some("FALL"));
        let mut other_timezone = autumn_second.clone();
        other_timezone.aircraft.as_mut().unwrap().timezone = "UTC".into();
        store
            .record_aircraft(&[autumn_first.clone(), autumn_second.clone(), other_timezone])
            .unwrap();
        let autumn = store.aircraft_history("2026-11-01").unwrap();
        assert_eq!(autumn.total_count, 2);
        assert_eq!(autumn.entries[0].first_seen_at_ms, autumn_first.event_at_ms);
        assert_eq!(autumn.entries[0].last_seen_at_ms, autumn_second.event_at_ms);
    }

    #[test]
    fn equal_time_route_enrichment_preserves_source_card_and_first_shown_snapshot() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let first = aircraft("2026-10-12T14:00:00Z", Some("TEST1"));
        store.record_aircraft(std::slice::from_ref(&first)).unwrap();
        let mut enriched = first.clone();
        enriched.aircraft.as_mut().unwrap().listed_route = Some(crate::route::ListedRoute {
            origin: "BOS".into(),
            destination: "LAX".into(),
            origin_latitude: 42.3656,
            origin_longitude: -71.0096,
            destination_latitude: 33.9425,
            destination_longitude: -118.4081,
        });
        enriched.card.parts[0].lines.push("LISTED BOS > LAX".into());
        store
            .record_aircraft(std::slice::from_ref(&enriched))
            .unwrap();
        let unshown = store.aircraft_history("2026-10-12").unwrap();
        assert_eq!(unshown.not_shown_count, 1);
        assert_eq!(
            unshown.entries[0].observation,
            *enriched.aircraft.as_ref().unwrap()
        );
        assert_eq!(unshown.entries[0].card, enriched.card);
        let mut fitted = first.card.clone();
        fitted.parts[0].id.push_str(":page:1");
        let shown_at = first.event_at_ms + 1000;
        store
            .mark_aircraft_shown(first.aircraft.as_ref().unwrap(), &fitted, shown_at)
            .unwrap();
        store
            .mark_aircraft_shown(
                enriched.aircraft.as_ref().unwrap(),
                &enriched.card,
                shown_at + 1000,
            )
            .unwrap();
        let history = store.aircraft_history("2026-10-12").unwrap();
        let record = &history.entries[0];
        assert_eq!(record.first_seen_at_ms, first.event_at_ms);
        assert_eq!(record.last_seen_at_ms, first.event_at_ms);
        assert_eq!(record.observation, enriched.aircraft.unwrap());
        assert_eq!(record.card, enriched.card);
        assert_eq!(record.shown_at_ms, Some(shown_at));
        assert_eq!(record.shown_observation, first.aircraft);
        assert_eq!(record.shown_card.as_ref(), Some(&fitted));
    }

    #[test]
    fn first_shown_snapshot_survives_newer_polls_and_restart() {
        let path = std::env::temp_dir().join(format!(
            "almanac-aircraft-{}-{}.sqlite3",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let first = aircraft("2026-10-12T23:59:00-04:00", Some("TEST1"));
        let mut newer = aircraft("2026-10-12T23:59:30-04:00", Some("TEST1"));
        newer.card.parts[0].lines.push("LATEST".into());
        let shown_at = at("2026-10-13T00:00:00-04:00");
        {
            let mut store = Store::open(&path).unwrap();
            store
                .record_aircraft(&[first.clone(), newer.clone()])
                .unwrap();
            store
                .mark_aircraft_shown(first.aircraft.as_ref().unwrap(), &first.card, shown_at)
                .unwrap();
            store
                .mark_aircraft_shown(
                    newer.aircraft.as_ref().unwrap(),
                    &newer.card,
                    shown_at + 60_000,
                )
                .unwrap();
            store
                .save_history(&[Start {
                    kind: InterruptKind::Aircraft,
                    event_id: "old000".into(),
                    started_at_ms: shown_at,
                }])
                .unwrap();
            assert_eq!(store.aircraft_history("2026-10-12").unwrap().total_count, 1);
            assert_eq!(store.aircraft_history("2026-10-13").unwrap().total_count, 0);
            store.save_history(&[]).unwrap();
        }
        let mut store = Store::open(&path).unwrap();
        let history = store.aircraft_history("2026-10-12").unwrap();
        assert_eq!(
            (
                history.total_count,
                history.shown_count,
                history.not_shown_count
            ),
            (1, 1, 0)
        );
        let record = &history.entries[0];
        assert_eq!(record.observation, newer.aircraft.unwrap());
        assert_eq!(record.card, newer.card);
        assert_eq!(record.shown_at_ms, Some(shown_at));
        assert_eq!(record.shown_observation, first.aircraft);
        assert_eq!(record.shown_card.as_ref(), Some(&first.card));
        assert!(store
            .aircraft_history("2026-10-13")
            .unwrap()
            .entries
            .is_empty());
        let unarchived = aircraft("2026-10-13T09:00:00-04:00", Some("NEW"));
        store
            .mark_aircraft_shown(
                unarchived.aircraft.as_ref().unwrap(),
                &unarchived.card,
                unarchived.event_at_ms + 1000,
            )
            .unwrap();
        assert_eq!(store.aircraft_history("2026-10-13").unwrap().shown_count, 1);
        drop(store);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn failed_aircraft_batch_and_shown_snapshot_roll_back_every_write() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let first = aircraft("2026-10-12T14:00:00Z", Some("GOOD"));
        let rejected = aircraft("2026-10-12T14:01:00Z", Some("REJECT"));
        store.db.execute_batch("CREATE TRIGGER reject_aircraft BEFORE INSERT ON aircraft_history WHEN NEW.callsign='REJECT' BEGIN SELECT RAISE(FAIL, 'test storage failure'); END;").unwrap();
        assert!(store.record_aircraft(&[first.clone(), rejected]).is_err());
        assert_eq!(store.aircraft_history("2026-10-12").unwrap().total_count, 0);
        store.db.execute_batch("CREATE TRIGGER reject_shown BEFORE UPDATE ON aircraft_history WHEN NEW.shown_at_ms IS NOT NULL BEGIN SELECT RAISE(FAIL, 'test storage failure'); END;").unwrap();
        assert!(store
            .mark_aircraft_shown(
                first.aircraft.as_ref().unwrap(),
                &first.card,
                first.event_at_ms + 1000
            )
            .is_err());
        assert_eq!(store.aircraft_history("2026-10-12").unwrap().total_count, 0);
        store.record_aircraft(std::slice::from_ref(&first)).unwrap();
        let newer = aircraft("2026-10-12T14:02:00Z", Some("GOOD"));
        assert!(store
            .mark_aircraft_shown(
                newer.aircraft.as_ref().unwrap(),
                &newer.card,
                newer.event_at_ms + 1000
            )
            .is_err());
        let history = store.aircraft_history("2026-10-12").unwrap();
        assert_eq!(history.entries[0].last_seen_at_ms, first.event_at_ms);
        assert!(history.entries[0].shown_at_ms.is_none());
    }

    #[test]
    fn aircraft_history_rejects_bad_dates_and_invalid_observations() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        for date in [
            "",
            "2026-2-01",
            "2026-02-29",
            "2026-10-12T00:00:00Z",
            " 2026-10-12",
            "２０２６-10-12",
            "2026-13-01",
            "2026-10-12' OR 1=1",
        ] {
            assert!(store.aircraft_history(date).is_err(), "{date}");
        }
        assert_eq!(store.aircraft_history("2024-02-29").unwrap().total_count, 0);
        let first = aircraft("2026-10-12T14:00:00Z", Some("TEST1"));
        let mut bad_timezone = first.clone();
        bad_timezone.aircraft.as_mut().unwrap().timezone = "invalid/timezone".into();
        let mut bad_position = first.clone();
        bad_position.aircraft.as_mut().unwrap().latitude = f64::NAN;
        let mut bad_identity = first.clone();
        bad_identity.aircraft.as_mut().unwrap().event_id = "other0".into();
        for invalid in [bad_timezone, bad_position, bad_identity] {
            assert!(store.record_aircraft(&[first.clone(), invalid]).is_err());
            assert!(store
                .aircraft_history("2026-10-12")
                .unwrap()
                .entries
                .is_empty());
        }
    }

    #[test]
    fn aircraft_history_json_is_explicit_and_legacy_interrupts_still_load() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let first = aircraft("2026-10-12T14:00:00Z", Some("TEST1"));
        store.record_aircraft(std::slice::from_ref(&first)).unwrap();
        let history = store.aircraft_history("2026-10-12").unwrap();
        let mut json = serde_json::to_value(&history).unwrap();
        assert_eq!(json["formatVersion"], 1);
        assert_eq!(json["notShownCount"], 1);
        assert_eq!(json["entries"][0]["observation"]["altitudeFt"], 3210.5);
        assert!(json["entries"][0]["shownObservation"].is_null());
        assert_eq!(
            serde_json::from_value::<DailyAircraftHistory>(json.clone()).unwrap(),
            history
        );
        json["entries"][0]["observation"]["unrecognized"] = serde_json::json!(true);
        assert!(serde_json::from_value::<DailyAircraftHistory>(json).is_err());
        let mut json = serde_json::to_value(&first).unwrap();
        json.as_object_mut().unwrap().remove("aircraft");
        let legacy: Interrupt = serde_json::from_value(json.clone()).unwrap();
        assert!(legacy.aircraft.is_none());
        assert_eq!(serde_json::to_value(legacy).unwrap(), json);
    }

    const NOW: i64 = 1_700_000_000_000;
    fn policy() -> Policy {
        Policy {
            interval_seconds: 30,
            max_requests_per_day: 2,
        }
    }
    #[test]
    fn metadata_refresh_reserves_all_requests_or_none() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let mut policy = policy();
        policy.max_requests_per_day = 5;
        let (budget, reserved) = store
            .claim_budget_requests("budget:routes", NOW, &policy, 4)
            .unwrap();
        assert_eq!(reserved, 4);
        assert_eq!(budget.attempts, vec![NOW; 4]);
        assert_eq!(
            store
                .claim_budget_requests("budget:routes", NOW + 1, &policy, 4)
                .unwrap()
                .1,
            0
        );
        let (budget, reserved) = store
            .claim_budget_requests("budget:routes", NOW + 30_000, &policy, 4)
            .unwrap();
        assert_eq!(reserved, 0);
        assert_eq!(budget.attempts, vec![NOW; 4]);
        assert_eq!(budget.next_attempt_ms, NOW + 86_400_000);
        assert_eq!(
            store
                .claim_budget_requests("budget:routes", NOW + 60_000, &policy, 4)
                .unwrap()
                .1,
            0
        );
        let (budget, reserved) = store
            .claim_budget_requests("budget:routes", NOW + 86_400_000, &policy, 3)
            .unwrap();
        assert_eq!(reserved, 3);
        assert_eq!(budget.attempts, vec![NOW + 86_400_000; 3]);
    }
    #[test]
    fn concurrent_connections_share_request_claims_and_the_daily_cap() {
        let path = std::env::temp_dir().join(format!(
            "almanac-budget-{}-{}.sqlite3",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let first = Store::open(&path).unwrap();
        let second = Store::open(&path).unwrap();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let threads = [first, second].map(|mut store| {
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                let claim = store.claim_budget("budget:test", NOW, &policy()).unwrap();
                (store, claim)
            })
        });
        let [(mut first, a), (second, b)] = threads.map(|thread| thread.join().unwrap());
        assert_ne!(a.1, b.1);
        assert_eq!(a.0.attempts, vec![NOW]);
        assert_eq!(a.0, b.0);
        let (budget, claimed) = first
            .claim_budget("budget:test", NOW + 30_000, &policy())
            .unwrap();
        assert!(claimed);
        assert_eq!(budget.attempts, vec![NOW, NOW + 30_000]);
        let (denied, claimed) = first
            .claim_budget("budget:test", NOW + 60_000, &policy())
            .unwrap();
        assert!(!claimed);
        assert_eq!(denied.attempts, budget.attempts);
        assert_eq!(denied.next_attempt_ms, NOW + 86_400_000);
        assert_eq!(
            second.get::<Budget>("budget:test").unwrap().unwrap(),
            denied
        );
        drop(first);
        drop(second);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn stale_completion_cannot_erase_claims_or_shorten_backoff() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        let (mut stale, _) = store.claim_budget("budget:test", NOW, &policy()).unwrap();
        let (mut newer, _) = store
            .claim_budget("budget:test", NOW + 30_000, &policy())
            .unwrap();
        newer.failure(NOW + 31_000, &policy(), Some(7200));
        store.save_budget_result("budget:test", &newer).unwrap();
        stale.success(NOW + 32_000, &policy());
        store.save_budget_result("budget:test", &stale).unwrap();
        assert_eq!(store.get::<Budget>("budget:test").unwrap().unwrap(), newer);
    }
    #[test]
    fn invalid_persisted_budget_fails_closed() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        store.put("budget:test", &"invalid budget").unwrap();
        assert!(store.claim_budget("budget:test", NOW, &policy()).is_err());
        assert_eq!(
            store.get::<String>("budget:test").unwrap().as_deref(),
            Some("invalid budget")
        );
    }
    #[test]
    fn failed_budget_write_does_not_grant_or_persist_a_claim() {
        let mut store = Store::open(Path::new(":memory:")).unwrap();
        store.db.execute_batch("CREATE TRIGGER reject_budget BEFORE INSERT ON cache WHEN NEW.key='budget:test' BEGIN SELECT RAISE(FAIL, 'test storage failure'); END;").unwrap();
        assert!(store.claim_budget("budget:test", NOW, &policy()).is_err());
        assert!(store.get::<Budget>("budget:test").unwrap().is_none());
    }
    #[test]
    fn storage_roundtrip_and_daily_pin() {
        let s = Store::open(Path::new(":memory:")).unwrap();
        s.put("config", &"02108").unwrap();
        assert_eq!(s.get::<String>("config").unwrap().unwrap(), "02108");
        s.pin("word_of_day", "2026-10-12", "word-1").unwrap();
        assert_eq!(
            s.daily("word_of_day", "2026-10-12").unwrap().as_deref(),
            Some("word-1")
        );
        assert_eq!(
            s.recent("word_of_day", "2026-09-01").unwrap(),
            vec!["word-1"]
        );
    }
}
