use crate::content::{Channel, Context};
use crate::model::{Card, Message};
use crate::providers::{read_response, Location, ProviderError};
use chrono::{DateTime, Duration, Utc};
use chrono_tz::Tz;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const MAX_ALERTS: usize = 512;
const FRESH_MINUTES: i64 = 15;
const USER_AGENT: &str = concat!(
    "FlappyBoard/",
    env!("CARGO_PKG_VERSION"),
    " (ambient almanac)"
);

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AlertsSnapshot {
    pub fetched_at: DateTime<Utc>,
    pub location: Location,
    pub alerts: Vec<WeatherAlert>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WeatherAlert {
    pub id: String,
    pub event: String,
    pub severity: String,
    pub message_type: String,
    pub sent: DateTime<Utc>,
    pub effective: DateTime<Utc>,
    pub onset: Option<DateTime<Utc>>,
    pub expires: DateTime<Utc>,
    pub ends: Option<DateTime<Utc>>,
    pub references: Vec<String>,
}

impl WeatherAlert {
    fn valid_until(&self) -> DateTime<Utc> {
        self.ends
            .map_or(self.expires, |ends| ends.min(self.expires))
    }

    fn valid(&self) -> bool {
        identifier(&self.id)
            && !self.event.trim().is_empty()
            && self.event.len() <= 128
            && self.event.bytes().all(|byte| (32..=126).contains(&byte))
            && matches!(self.message_type.as_str(), "Alert" | "Update" | "Cancel")
            && self.expires > self.effective
            && self.references.len() <= MAX_ALERTS
            && self.references.iter().all(|id| identifier(id))
    }
}

impl AlertsSnapshot {
    pub fn matches_location(&self, location: &Location) -> bool {
        self.location == *location && location.validate().is_ok()
    }

    pub fn is_fresh(&self, now: DateTime<Utc>) -> bool {
        self.fetched_at <= now
            && now - self.fetched_at < Duration::minutes(FRESH_MINUTES)
            && self.location.validate().is_ok()
    }

    pub fn active_alerts(&self, now: DateTime<Utc>) -> impl Iterator<Item = &WeatherAlert> {
        // Replacements stay authoritative after their own expiry: an expired update
        // must not resurrect an earlier version with a later information expiry.
        let superseded: HashSet<_> = self
            .alerts
            .iter()
            .filter(|alert| {
                alert.valid()
                    && matches!(alert.message_type.as_str(), "Update" | "Cancel")
                    && alert.sent <= now
                    && alert.effective <= now
            })
            .flat_map(|alert| alert.references.iter().map(String::as_str))
            .collect();
        self.alerts.iter().filter(move |alert| {
            alert.valid()
                && matches!(alert.message_type.as_str(), "Alert" | "Update")
                && alert.sent <= now
                && alert.effective <= now
                && now < alert.valid_until()
                && !superseded.contains(alert.id.as_str())
        })
    }
}

#[derive(Deserialize)]
struct AlertCollection {
    #[serde(rename = "type")]
    kind: String,
    features: Vec<AlertFeature>,
    pagination: Option<Pagination>,
}

#[derive(Deserialize)]
struct Pagination {
    next: Option<String>,
}

#[derive(Deserialize)]
struct AlertFeature {
    #[serde(rename = "type")]
    kind: String,
    properties: RawAlert,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAlert {
    id: String,
    event: String,
    severity: String,
    status: String,
    scope: String,
    message_type: String,
    sent: DateTime<Utc>,
    effective: DateTime<Utc>,
    onset: Option<DateTime<Utc>>,
    expires: DateTime<Utc>,
    ends: Option<DateTime<Utc>>,
    references: Vec<RawReference>,
}

#[derive(Deserialize)]
struct RawReference {
    identifier: String,
    sent: DateTime<Utc>,
}

fn identifier(value: &str) -> bool {
    !value.is_empty() && value.len() <= 512 && value.bytes().all(|byte| (33..=126).contains(&byte))
}

pub(crate) fn parse_alerts(
    bytes: &[u8],
    location: &Location,
    fetched_at: DateTime<Utc>,
) -> Result<AlertsSnapshot, String> {
    location.validate()?;
    let invalid = "NWS alerts returned an invalid or incomplete response.";
    if bytes.len() > MAX_RESPONSE_BYTES {
        return Err("NWS alerts exceeded the response size limit.".into());
    }
    let raw: AlertCollection = serde_json::from_slice(bytes).map_err(|_| invalid.to_string())?;
    if raw.kind != "FeatureCollection"
        || raw.features.len() > MAX_ALERTS
        || raw.pagination.is_some_and(|page| page.next.is_some())
    {
        return Err(invalid.into());
    }
    let mut alerts = Vec::new();
    let mut ids = HashSet::new();
    for feature in raw.features {
        if feature.kind != "Feature" {
            return Err(invalid.into());
        }
        let raw = feature.properties;
        if raw.status != "Actual"
            || raw.scope != "Public"
            || !matches!(raw.message_type.as_str(), "Alert" | "Update" | "Cancel")
        {
            continue;
        }
        if raw
            .references
            .iter()
            .any(|reference| reference.sent > raw.sent || reference.identifier == raw.id)
        {
            return Err(invalid.into());
        }
        let alert = WeatherAlert {
            id: raw.id,
            event: raw.event.split_whitespace().collect::<Vec<_>>().join(" "),
            severity: raw.severity,
            message_type: raw.message_type,
            sent: raw.sent,
            effective: raw.effective,
            onset: raw.onset,
            expires: raw.expires,
            ends: raw.ends,
            references: raw
                .references
                .into_iter()
                .map(|item| item.identifier)
                .collect(),
        };
        if !alert.valid() || !ids.insert(alert.id.clone()) {
            return Err(invalid.into());
        }
        alerts.push(alert);
    }
    // Stable chronological ordering supports a fair rotation without alarm priority.
    alerts.sort_by(|left, right| left.sent.cmp(&right.sent).then(left.id.cmp(&right.id)));
    Ok(AlertsSnapshot {
        fetched_at,
        location: location.clone(),
        alerts,
    })
}

pub async fn fetch_alerts(
    client: &Client,
    location: &Location,
) -> Result<AlertsSnapshot, ProviderError> {
    location.validate()?;
    let response = client
        .get("https://api.weather.gov/alerts/active")
        .query(&[(
            "point",
            format!("{},{}", location.latitude, location.longitude),
        )])
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .header(reqwest::header::ACCEPT, "application/geo+json")
        .timeout(std::time::Duration::from_secs(20))
        .send()
        .await
        .map_err(|_| "NWS alerts could not connect. Retry later.".to_string())?;
    parse_alerts(
        &read_response(response, MAX_RESPONSE_BYTES).await?,
        location,
        Utc::now(),
    )
    .map_err(Into::into)
}

pub struct WeatherAlerts;

impl WeatherAlerts {
    pub fn cards(&self, context: &Context<'_>) -> Vec<Card> {
        let Some((snapshot, location)) = context.alerts.zip(context.location) else {
            return Vec::new();
        };
        if !snapshot.is_fresh(context.now) || !snapshot.matches_location(location) {
            return Vec::new();
        }
        let Ok(zone) = location.timezone.parse::<Tz>() else {
            return Vec::new();
        };
        snapshot
            .active_alerts(context.now)
            .map(|alert| {
                let until = alert.valid_until().with_timezone(&zone);
                let item_id = format!("nws:{}:{}", alert.id, alert.sent.timestamp());
                Card {
                    channel_id: self.id().into(),
                    parts: vec![Message {
                        id: format!("{item_id}:0"),
                        lines: vec![
                            "WEATHER DEPARTMENT".into(),
                            alert.event.to_uppercase(),
                            format!("UNTIL {}", until.format("%b %d %H:%M")).to_uppercase(),
                            format!("{}/NWS", until.format("%Z")),
                        ],
                        cells: Vec::new(),
                    }],
                    item_id,
                    dwell_ms: 45_000,
                    valid_on: None,
                    valid_until_ms: Some(
                        snapshot
                            .alerts
                            .iter()
                            .filter(|successor| {
                                successor.valid()
                                    && matches!(
                                        successor.message_type.as_str(),
                                        "Update" | "Cancel"
                                    )
                                    && successor.references.contains(&alert.id)
                            })
                            .map(|successor| successor.sent.max(successor.effective))
                            .filter(|effective| *effective > context.now)
                            .fold(
                                alert
                                    .valid_until()
                                    .min(snapshot.fetched_at + Duration::minutes(FRESH_MINUTES)),
                                DateTime::min,
                            )
                            .timestamp_millis(),
                    ),
                }
            })
            .collect()
    }
}

impl Channel for WeatherAlerts {
    fn id(&self) -> &'static str {
        "nws_alerts"
    }

    fn compose(&self, context: &Context<'_>) -> Option<Card> {
        self.cards(context).into_iter().next()
    }

    fn candidates(&self, context: &Context<'_>) -> Vec<Card> {
        self.cards(context)
    }

    fn repeat_after_ms(&self) -> Option<i64> {
        Some(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use unicode_segmentation::UnicodeSegmentation;

    fn now() -> DateTime<Utc> {
        "2026-10-13T12:00:00Z".parse().unwrap()
    }

    fn location() -> Location {
        Location {
            postal_code: "66938".into(),
            latitude: 39.7456,
            longitude: -97.0892,
            timezone: "America/Chicago".into(),
            elevation: 0.0,
        }
    }

    fn feature(id: &str, event: &str) -> Value {
        json!({
            "type": "Feature", "geometry": null,
            "properties": {
                "id": id, "event": event, "severity": "Moderate",
                "status": "Actual", "scope": "Public", "messageType": "Alert",
                "sent": "2026-10-13T11:00:00Z", "effective": "2026-10-13T11:00:00Z",
                "onset": "2026-10-13T18:00:00Z", "expires": "2026-10-13T23:00:00Z",
                "ends": "2026-10-14T06:00:00Z", "references": [],
                "areaDesc": "DO NOT SHOW HOME AREA", "headline": "DO NOT SHOW HOME HEADLINE",
                "description": "DO NOT SHOW BOILERPLATE", "instruction": "DO NOT SHOW ADVICE"
            }
        })
    }

    fn collection(features: Vec<Value>) -> Value {
        json!({"type":"FeatureCollection", "features":features})
    }

    fn parse(value: Value) -> Result<AlertsSnapshot, String> {
        parse_alerts(&serde_json::to_vec(&value).unwrap(), &location(), now())
    }

    fn context<'a>(
        snapshot: &'a AlertsSnapshot,
        location: &'a Location,
        now: DateTime<Utc>,
    ) -> Context<'a> {
        Context {
            now,
            location: Some(location),
            weather: None,
            alerts: Some(snapshot),
            earthquakes: None,
        }
    }

    #[test]
    fn empty_active_collection_is_successful_and_produces_no_card() {
        let snapshot = parse(collection(vec![])).unwrap();
        assert!(snapshot.is_fresh(now()));
        assert_eq!(snapshot.active_alerts(now()).count(), 0);
        assert!(WeatherAlerts
            .compose(&context(&snapshot, &location(), now()))
            .is_none());
    }

    #[test]
    fn only_actual_public_alerts_are_eligible_and_future_onset_is_still_an_active_watch() {
        let mut features = vec![feature("watch", "Flood Watch")];
        for (id, field, value) in [
            ("test", "status", "Test"),
            ("exercise", "status", "Exercise"),
            ("draft", "status", "Draft"),
            ("system", "status", "System"),
            ("private", "scope", "Private"),
            ("restricted", "scope", "Restricted"),
            ("ack", "messageType", "Ack"),
            ("error", "messageType", "Error"),
        ] {
            let mut alert = feature(id, "Tornado Warning");
            alert["properties"][field] = value.into();
            features.push(alert);
        }
        let snapshot = parse(collection(features)).unwrap();
        let eligible: Vec<_> = snapshot.active_alerts(now()).collect();
        assert_eq!(eligible.len(), 1);
        assert_eq!(eligible[0].event, "Flood Watch");
        assert!(eligible[0].onset.unwrap() > now());
    }

    #[test]
    fn update_and_cancellation_references_do_not_resurrect_old_versions() {
        let original = feature("original", "Flood Watch");
        let mut update = feature("update", "Flood Watch");
        update["properties"]["messageType"] = "Update".into();
        update["properties"]["sent"] = "2026-10-13T11:10:00Z".into();
        update["properties"]["effective"] = "2026-10-13T11:10:00Z".into();
        update["properties"]["expires"] = "2026-10-13T12:01:00Z".into();
        update["properties"]["references"] =
            json!([{"identifier":"original","sent":"2026-10-13T11:00:00Z"}]);
        let updated = parse(collection(vec![original.clone(), update.clone()])).unwrap();
        assert_eq!(updated.active_alerts(now()).next().unwrap().id, "update");
        assert_eq!(
            updated.active_alerts(now() + Duration::minutes(1)).count(),
            0
        );

        let mut cancel = feature("cancel", "Flood Watch");
        cancel["properties"]["messageType"] = "Cancel".into();
        cancel["properties"]["sent"] = "2026-10-13T11:20:00Z".into();
        cancel["properties"]["effective"] = "2026-10-13T11:20:00Z".into();
        cancel["properties"]["expires"] = "2026-10-13T11:30:00Z".into();
        cancel["properties"]["references"] = json!([
            {"identifier":"original","sent":"2026-10-13T11:00:00Z"},
            {"identifier":"update","sent":"2026-10-13T11:10:00Z"}
        ]);
        let cancelled = parse(collection(vec![original.clone(), update, cancel.clone()])).unwrap();
        assert_eq!(cancelled.active_alerts(now()).count(), 0);
        cancel["properties"]["status"] = "Test".into();
        assert_eq!(
            parse(collection(vec![original.clone(), cancel.clone()]))
                .unwrap()
                .active_alerts(now())
                .count(),
            1
        );

        cancel["properties"]["status"] = "Actual".into();
        cancel["properties"]["effective"] = "2026-10-13T12:01:00Z".into();
        cancel["properties"]["expires"] = "2026-10-13T12:02:00Z".into();
        let future_cancel = parse(collection(vec![original, cancel])).unwrap();
        assert_eq!(future_cancel.active_alerts(now()).count(), 1);
        assert_eq!(
            WeatherAlerts.cards(&context(&future_cancel, &location(), now()))[0].valid_until_ms,
            Some((now() + Duration::minutes(1)).timestamp_millis())
        );
        assert_eq!(
            future_cancel
                .active_alerts(now() + Duration::minutes(1))
                .count(),
            0
        );
    }

    #[test]
    fn effective_end_and_expiry_boundaries_are_applied_at_composition() {
        let mut alert = feature("timing", "Wind Advisory");
        alert["properties"]["effective"] = "2026-10-13T12:01:00Z".into();
        alert["properties"]["ends"] = "2026-10-13T12:03:00Z".into();
        let snapshot = parse(collection(vec![alert])).unwrap();
        assert_eq!(snapshot.active_alerts(now()).count(), 0);
        assert_eq!(
            snapshot.active_alerts(now() + Duration::minutes(1)).count(),
            1
        );
        assert_eq!(
            snapshot.active_alerts(now() + Duration::minutes(3)).count(),
            0
        );
        let cards = WeatherAlerts.cards(&context(
            &snapshot,
            &location(),
            now() + Duration::minutes(1),
        ));
        assert_eq!(
            cards[0].valid_until_ms,
            Some((now() + Duration::minutes(3)).timestamp_millis())
        );
    }

    #[test]
    fn malformed_and_incomplete_payloads_fail_instead_of_claiming_no_alerts() {
        for payload in [
            json!({}),
            json!([]),
            json!({"type":"FeatureCollection"}),
            json!({"type":"FeatureCollection","features":null}),
            json!({"type":"Feature","features":[]}),
            json!({"type":"FeatureCollection","features":[],"pagination":{"next":"https://api.weather.gov/alerts?cursor=2"}}),
        ] {
            assert!(parse(payload).is_err());
        }
        for (field, value) in [
            ("id", json!("")),
            ("event", json!("")),
            ("expires", json!(null)),
            ("expires", json!("bad time")),
            ("expires", json!("2026-10-13T10:00:00Z")),
            (
                "references",
                json!([{"identifier":"prior","sent":"2026-10-13T23:00:00Z"}]),
            ),
        ] {
            let mut alert = feature("bad", "Wind Advisory");
            alert["properties"][field] = value;
            assert!(parse(collection(vec![alert])).is_err(), "{field}");
        }
        let duplicate = feature("duplicate", "Wind Advisory");
        assert!(parse(collection(vec![duplicate.clone(), duplicate])).is_err());
        assert!(parse(collection(
            (0..=MAX_ALERTS)
                .map(|id| feature(&id.to_string(), "Wind Advisory"))
                .collect()
        ))
        .is_err());
    }

    #[test]
    fn stale_future_or_different_location_cache_never_creates_cards() {
        let snapshot = parse(collection(vec![feature("a", "Wind Advisory")])).unwrap();
        let mut elsewhere = location();
        elsewhere.longitude += 0.01;
        for at in [
            now() - Duration::seconds(1),
            now() + Duration::minutes(FRESH_MINUTES),
        ] {
            assert!(!snapshot.is_fresh(at));
            assert!(WeatherAlerts
                .cards(&context(&snapshot, &location(), at))
                .is_empty());
        }
        assert!(snapshot.is_fresh(now() + Duration::minutes(14)));
        assert!(WeatherAlerts
            .cards(&context(&snapshot, &elsewhere, now()))
            .is_empty());
        let restored: AlertsSnapshot =
            serde_json::from_slice(&serde_json::to_vec(&snapshot).unwrap()).unwrap();
        assert!(restored.matches_location(&location()));
        assert_eq!(restored.active_alerts(now()).count(), 1);
    }

    #[test]
    fn every_message_gets_a_compact_stable_card_without_places_or_advice() {
        let snapshot = parse(collection(vec![
            feature("b", "Severe Thunderstorm Warning"),
            feature("a", "Hurricane Force Wind Watch"),
            feature("c", "Small Craft Advisory"),
        ]))
        .unwrap();
        let location = location();
        let context = context(&snapshot, &location, now());
        let cards = WeatherAlerts.candidates(&context);
        assert_eq!(cards.len(), 3);
        assert!(cards[0].item_id.contains("nws:a:"));
        assert_eq!(cards, WeatherAlerts.cards(&context));
        assert_eq!(WeatherAlerts.repeat_after_ms(), Some(0));
        for card in cards {
            assert_eq!(
                card.valid_until_ms,
                Some((now() + Duration::minutes(15)).timestamp_millis())
            );
            let fitted = card.fit(6, 22);
            assert_eq!(fitted.parts.len(), 1);
            let text = fitted.parts[0].lines.join("\n");
            assert!(text.contains("WEATHER DEPARTMENT"));
            assert!(text.contains("UNTIL OCT 13 18:00"));
            assert!(text.contains("CDT/NWS"));
            for forbidden in ["DO NOT SHOW", "66938", "39.7456", "-97.0892"] {
                assert!(!text.contains(forbidden));
            }
            assert!(fitted.parts[0].lines.len() <= 6);
            assert!(fitted.parts[0]
                .lines
                .iter()
                .all(|line| line.graphemes(true).count() <= 22));
        }
    }

    #[tokio::test]
    #[ignore = "live explicit public test point from NWS_EMPIRICAL_LOCATION_FILE; requires network"]
    async fn live_nws_positive_point_snapshot() {
        let path = std::env::var("NWS_EMPIRICAL_LOCATION_FILE").expect(
            "Set NWS_EMPIRICAL_LOCATION_FILE to an explicitly chosen public test-location JSON",
        );
        let location: Location = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let snapshot = fetch_alerts(&Client::new(), &location).await.unwrap();
        let now = Utc::now();
        let cards: Vec<_> = WeatherAlerts
            .cards(&context(&snapshot, &location, now))
            .into_iter()
            .map(|card| card.fit(6, 22))
            .collect();
        assert!(
            !cards.is_empty(),
            "The explicit test point has no currently eligible alerts"
        );
        assert!(cards
            .iter()
            .all(|card| card.parts.iter().all(|part| part.lines.len() <= 6
                && part
                    .lines
                    .iter()
                    .all(|line| line.graphemes(true).count() <= 22))));
        let output =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/empirical-feeds");
        std::fs::create_dir_all(&output).unwrap();
        std::fs::write(
            output.join("nws-positive-snapshot.json"),
            serde_json::to_vec_pretty(&snapshot).unwrap(),
        )
        .unwrap();
        std::fs::write(
            output.join("nws-positive-cards.json"),
            serde_json::to_vec_pretty(&cards).unwrap(),
        )
        .unwrap();
        eprintln!(
            "NWS positive point: {} actual public records, {} cards; {}",
            snapshot.alerts.len(),
            cards.len(),
            output.display()
        );
        for card in cards {
            eprintln!("{}", card.parts[0].lines.join("\n"));
        }
    }

    #[tokio::test]
    #[ignore = "live official NWS public sample point and national feed; requires network"]
    async fn live_nws_public_point_and_real_alert_cards() {
        let client = Client::new();
        let location = location();
        let point = fetch_alerts(&client, &location).await.unwrap();
        assert!(point.matches_location(&location));
        assert!(point.is_fresh(Utc::now()));
        // NWS publishes this sample point in its API documentation. The national
        // response below is only a positive rendering probe, never a local feed.
        let response = client
            .get("https://api.weather.gov/alerts/active")
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .header(reqwest::header::ACCEPT, "application/geo+json")
            .timeout(std::time::Duration::from_secs(20))
            .send()
            .await
            .unwrap();
        let bytes = read_response(response, MAX_RESPONSE_BYTES).await.unwrap();
        let fetched_at = Utc::now();
        let snapshot = parse_alerts(&bytes, &location, fetched_at).unwrap();
        let cards = WeatherAlerts.cards(&context(&snapshot, &location, fetched_at));
        assert!(
            !cards.is_empty(),
            "No real active alert was available for a positive rendering probe"
        );
        for card in &cards {
            let fitted = card.clone().fit(6, 22);
            assert!(fitted.parts.iter().all(|part| part.lines.len() <= 6
                && part
                    .lines
                    .iter()
                    .all(|line| line.graphemes(true).count() <= 22)));
        }
        let output =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/empirical-feeds");
        std::fs::create_dir_all(&output).unwrap();
        std::fs::write(output.join("nws-live-national.json"), bytes).unwrap();
        std::fs::write(
            output.join("nws-live-point-snapshot.json"),
            serde_json::to_vec_pretty(&point).unwrap(),
        )
        .unwrap();
        std::fs::write(
            output.join("nws-live-cards.json"),
            serde_json::to_vec_pretty(&cards).unwrap(),
        )
        .unwrap();
        eprintln!("NWS live: public sample point {} eligible; national {} actual public records, {} eligible cards; {}", point.active_alerts(fetched_at).count(), snapshot.alerts.len(), cards.len(), output.display());
        eprintln!(
            "Example:\n{}",
            cards[0].clone().fit(6, 22).parts[0].lines.join("\n")
        );
    }
}
