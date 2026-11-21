use crate::{
    content::{Channel, Context},
    model::{Card, Message},
    providers::{read_response, Location, ProviderError},
};
use chrono::{DateTime, Duration, Utc};
use chrono_tz::Tz;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const EARTHQUAKE_FEED_URL: &str =
    "https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/all_week.geojson";
const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;
const MAX_AGE: Duration = Duration::hours(1);
const EVENT_WINDOW: Duration = Duration::days(7);
const CLOCK_TOLERANCE: Duration = Duration::minutes(5);

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EarthquakeSnapshot {
    pub fetched_at: DateTime<Utc>,
    pub generated_at: DateTime<Utc>,
    pub earthquakes: Vec<Earthquake>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Earthquake {
    pub id: String,
    pub magnitude: f64,
    pub place: String,
    pub at: DateTime<Utc>,
    pub latitude: f64,
    pub longitude: f64,
    pub depth_km: Option<f64>,
}

impl EarthquakeSnapshot {
    pub fn is_fresh(&self, now: DateTime<Utc>) -> bool {
        [self.fetched_at, self.generated_at]
            .into_iter()
            .all(|at| at > now - MAX_AGE && at <= now + CLOCK_TOLERANCE)
    }

    pub fn eligible(&self, now: DateTime<Utc>, location: &Location) -> Vec<&Earthquake> {
        if !self.is_fresh(now) || location.validate().is_err() {
            return vec![];
        }
        let mut candidates: Vec<_> = self
            .earthquakes
            .iter()
            .filter_map(|earthquake| {
                let (distance_km, _) = distance_and_bearing(location, earthquake);
                (earthquake.at > now - EVENT_WINDOW
                    && earthquake.at <= now
                    && (2.0..=10.0).contains(&earthquake.magnitude)
                    && (earthquake.magnitude >= 6.0
                        || (earthquake.magnitude >= 4.5 && distance_km <= 1500.0)
                        || distance_km <= 300.0))
                    .then_some((earthquake, distance_km))
            })
            .collect();
        candidates.sort_by(|(left, left_distance), (right, right_distance)| {
            right
                .at
                .cmp(&left.at)
                .then_with(|| left_distance.total_cmp(right_distance))
                .then_with(|| right.magnitude.total_cmp(&left.magnitude))
                .then_with(|| left.id.cmp(&right.id))
        });
        candidates
            .into_iter()
            .map(|(earthquake, _)| earthquake)
            .collect()
    }
}

pub async fn fetch_earthquakes(client: &Client) -> Result<EarthquakeSnapshot, ProviderError> {
    let bytes = fetch_bytes(client).await?;
    parse_earthquakes(&bytes, Utc::now()).map_err(Into::into)
}

async fn fetch_bytes(client: &Client) -> Result<Vec<u8>, ProviderError> {
    let response = client
        .get(EARTHQUAKE_FEED_URL)
        .timeout(std::time::Duration::from_secs(15))
        .send()
        .await
        .map_err(|_| "USGS earthquake refresh could not connect. Retry later.")?;
    read_response(response, MAX_RESPONSE_BYTES).await
}

#[derive(Deserialize)]
struct Feed {
    #[serde(rename = "type")]
    kind: String,
    metadata: Metadata,
    features: Vec<Value>,
}

#[derive(Deserialize)]
struct Metadata {
    generated: i64,
    status: u16,
}

pub(crate) fn parse_earthquakes(
    bytes: &[u8],
    now: DateTime<Utc>,
) -> Result<EarthquakeSnapshot, String> {
    let feed: Feed = serde_json::from_slice(bytes)
        .map_err(|_| "USGS earthquake feed was not valid GeoJSON.".to_owned())?;
    if feed.kind != "FeatureCollection" || feed.metadata.status != 200 {
        return Err("USGS earthquake feed was not a successful FeatureCollection.".into());
    }
    let generated_at = DateTime::from_timestamp_millis(feed.metadata.generated)
        .ok_or("USGS earthquake feed had an invalid generation time.")?;
    let mut snapshot = EarthquakeSnapshot {
        fetched_at: now,
        generated_at,
        earthquakes: vec![],
    };
    if !snapshot.is_fresh(now) {
        return Err("USGS earthquake feed was stale or dated in the future.".into());
    }
    snapshot.earthquakes = feed
        .features
        .iter()
        .filter_map(|feature| parse_earthquake(feature, now))
        .collect();
    Ok(snapshot)
}

fn parse_earthquake(feature: &Value, now: DateTime<Utc>) -> Option<Earthquake> {
    if feature.get("type")?.as_str()? != "Feature" {
        return None;
    }
    let properties = feature.get("properties")?;
    if properties.get("type")?.as_str()? != "earthquake" {
        return None;
    }
    let id = feature.get("id")?.as_str()?.trim();
    if id.is_empty() || id.len() > 128 || !id.bytes().all(|byte| byte.is_ascii_graphic()) {
        return None;
    }
    let magnitude = finite_between(properties.get("mag")?, 2.0, 10.0)?;
    let place = properties.get("place")?.as_str()?;
    if place.len() > 256 || place.chars().any(|c| c.is_control() && !c.is_whitespace()) {
        return None;
    }
    let place = place.split_whitespace().collect::<Vec<_>>().join(" ");
    if place.is_empty() {
        return None;
    }
    let at = DateTime::from_timestamp_millis(properties.get("time")?.as_i64()?)?;
    if at <= now - EVENT_WINDOW || at > now {
        return None;
    }
    let geometry = feature.get("geometry")?;
    if geometry.get("type")?.as_str()? != "Point" {
        return None;
    }
    let coordinates = geometry.get("coordinates")?.as_array()?;
    if coordinates.len() != 3 {
        return None;
    }
    let longitude = finite_between(&coordinates[0], -180.0, 180.0)?;
    let latitude = finite_between(&coordinates[1], -90.0, 90.0)?;
    // USGS can report negative depths; missing or unusable depth does not erase the event.
    let depth_km = finite_between(&coordinates[2], -100.0, 1000.0);
    Some(Earthquake {
        id: id.into(),
        magnitude,
        place,
        at,
        latitude,
        longitude,
        depth_km,
    })
}

fn finite_between(value: &Value, min: f64, max: f64) -> Option<f64> {
    value
        .as_f64()
        .filter(|number| number.is_finite() && (min..=max).contains(number))
}

pub struct Earthquakes;

impl Earthquakes {
    pub fn cards(&self, context: &Context<'_>) -> Vec<Card> {
        let Some(snapshot) = context.earthquakes else {
            return vec![];
        };
        let Some(location) = context.location else {
            return vec![];
        };
        let Ok(zone) = location.timezone.parse::<Tz>() else {
            return vec![];
        };
        snapshot
            .eligible(context.now, location)
            .into_iter()
            .map(|earthquake| earthquake_card(snapshot, earthquake, location, zone, context.now))
            .collect()
    }
}

impl Channel for Earthquakes {
    fn id(&self) -> &'static str {
        "earthquakes"
    }
    fn compose(&self, context: &Context<'_>) -> Option<Card> {
        self.cards(context).into_iter().next()
    }
    fn candidates(&self, context: &Context<'_>) -> Vec<Card> {
        self.cards(context)
    }
    fn repeat_after_ms(&self) -> Option<i64> {
        Some(7_200_000)
    }
}

fn earthquake_card(
    snapshot: &EarthquakeSnapshot,
    earthquake: &Earthquake,
    location: &Location,
    zone: Tz,
    now: DateTime<Utc>,
) -> Card {
    let (distance_km, bearing) = distance_and_bearing(location, earthquake);
    let direction =
        ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][((bearing / 45.0).round() as usize) % 8];
    let mut lines = vec![
        format!("EARTH MOVED  M{:.1}", earthquake.magnitude),
        earthquake
            .place
            .replace(',', "")
            .trim_end_matches('.')
            .to_uppercase(),
        if distance_km < 1.609344 {
            "LESS THAN 1 MILE AWAY".into()
        } else {
            format!("~{} MI {direction} OF HOME", rounded_miles(distance_km))
        },
    ];
    if let Some(depth) = earthquake.depth_km {
        lines.push(format!("DEPTH {:.0} KM", depth.round() + 0.0));
    }
    let today = now.with_timezone(&zone).date_naive();
    let date = earthquake.at.with_timezone(&zone).date_naive();
    lines.push(
        if date == today {
            "EARLIER TODAY"
        } else if Some(date) == today.pred_opt() {
            "YESTERDAY"
        } else {
            "THIS WEEK"
        }
        .into(),
    );
    let item_id = format!("earthquake:{}", earthquake.id);
    Card {
        channel_id: "earthquakes".into(),
        parts: vec![Message {
            id: format!("{item_id}:0"),
            lines,
            cells: vec![],
        }],
        item_id,
        dwell_ms: 45_000,
        valid_on: Some(today.to_string()),
        valid_until_ms: Some(
            (snapshot.fetched_at + MAX_AGE)
                .min(snapshot.generated_at + MAX_AGE)
                .min(earthquake.at + EVENT_WINDOW)
                .timestamp_millis(),
        ),
    }
}

fn rounded_miles(distance_km: f64) -> String {
    let miles = distance_km / 1.609344;
    let step = 10_f64.powf(miles.log10().floor() - 1.0);
    let rounded = (miles / step).round() * step;
    if rounded < 10.0 {
        format!("{rounded:.1}")
    } else {
        format!("{rounded:.0}")
    }
}

fn distance_and_bearing(location: &Location, earthquake: &Earthquake) -> (f64, f64) {
    let from_lat = location.latitude.to_radians();
    let to_lat = earthquake.latitude.to_radians();
    let delta_lat = to_lat - from_lat;
    let delta_lon = (earthquake.longitude - location.longitude).to_radians();
    let haversine = (delta_lat / 2.0).sin().powi(2)
        + from_lat.cos() * to_lat.cos() * (delta_lon / 2.0).sin().powi(2);
    let distance_km = 2.0 * 6371.0088 * haversine.clamp(0.0, 1.0).sqrt().asin();
    let bearing = (delta_lon.sin() * to_lat.cos())
        .atan2(from_lat.cos() * to_lat.sin() - from_lat.sin() * to_lat.cos() * delta_lon.cos())
        .to_degrees()
        .rem_euclid(360.0);
    (distance_km, bearing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use unicode_segmentation::UnicodeSegmentation;

    fn now() -> DateTime<Utc> {
        "2026-10-13T12:00:00Z".parse().unwrap()
    }

    fn event(id: &str, magnitude: f64, minutes_ago: i64) -> Value {
        json!({
            "type": "Feature", "id": id,
            "properties": {
                "type": "earthquake", "mag": magnitude,
                "place": "52 km E of Kimbe, Papua New Guinea",
                "time": (now() - Duration::minutes(minutes_ago)).timestamp_millis()
            },
            "geometry": {"type": "Point", "coordinates": [0.0, 0.0, 10.5]}
        })
    }

    fn feed(features: Vec<Value>) -> Value {
        json!({
            "type": "FeatureCollection",
            "metadata": {"generated": now().timestamp_millis(), "status": 200},
            "features": features
        })
    }

    fn parse(value: Value) -> Result<EarthquakeSnapshot, String> {
        parse_earthquakes(&serde_json::to_vec(&value).unwrap(), now())
    }

    fn location() -> Location {
        Location {
            postal_code: "00000".into(),
            latitude: 0.0,
            longitude: 0.0,
            timezone: "UTC".into(),
            elevation: 0.0,
        }
    }

    fn compose(snapshot: &EarthquakeSnapshot, at: DateTime<Utc>) -> Option<Card> {
        Earthquakes.compose(&Context {
            now: at,
            location: Some(&location()),
            weather: None,
            alerts: None,
            earthquakes: Some(snapshot),
        })
    }

    #[test]
    fn rejects_invalid_envelope_generation_time_and_stale_feed() {
        for (pointer, replacement) in [
            ("/type", json!("Feature")),
            ("/metadata/status", json!(500)),
            ("/metadata/generated", Value::Null),
            (
                "/metadata/generated",
                json!((now() - MAX_AGE).timestamp_millis()),
            ),
            (
                "/metadata/generated",
                json!((now() + CLOCK_TOLERANCE + Duration::seconds(1)).timestamp_millis()),
            ),
            ("/features", Value::Null),
        ] {
            let mut input = feed(vec![]);
            *input.pointer_mut(pointer).unwrap() = replacement;
            assert!(parse(input).is_err(), "{pointer}");
        }
        assert!(parse(json!({})).is_err());
        assert!(parse_earthquakes(b"<html>unavailable</html>", now()).is_err());
    }

    #[test]
    fn bad_individual_records_do_not_hide_valid_earthquakes() {
        let good = event("good", 5.2, 5);
        let mut events = vec![good.clone(), Value::Null];
        for (pointer, replacement) in [
            ("/type", json!("Point")),
            ("/id", Value::Null),
            ("/properties/type", json!("quarry blast")),
            ("/properties/mag", Value::Null),
            ("/properties/mag", json!(1.9)),
            ("/properties/mag", json!(11.0)),
            ("/properties/place", Value::Null),
            ("/properties/place", json!(" \t ")),
            ("/properties/time", Value::Null),
            (
                "/properties/time",
                json!((now() - EVENT_WINDOW).timestamp_millis()),
            ),
            (
                "/properties/time",
                json!((now() + Duration::seconds(1)).timestamp_millis()),
            ),
            ("/geometry/type", json!("Polygon")),
            ("/geometry/coordinates", json!([150.0, -5.5])),
            ("/geometry/coordinates/0", json!(181.0)),
            ("/geometry/coordinates/1", json!(-91.0)),
            ("/geometry/coordinates/0", Value::Null),
        ] {
            let mut invalid = good.clone();
            *invalid.pointer_mut(pointer).unwrap() = replacement;
            events.push(invalid);
        }
        let snapshot = parse(feed(events)).unwrap();
        assert_eq!(snapshot.earthquakes.len(), 1);
        assert_eq!(snapshot.earthquakes[0].id, "good");
    }

    #[test]
    fn candidates_prefer_recency_then_closeness_then_magnitude() {
        let snapshot = parse(feed(vec![
            event("newer-weak", 4.8, 1),
            event("older-strong", 6.0, 30),
            event("newer-strong", 6.0, 10),
        ]))
        .unwrap();
        assert_eq!(snapshot.eligible(now(), &location())[0].id, "newer-weak");
        let mut reversed = snapshot.clone();
        reversed.earthquakes.reverse();
        assert_eq!(reversed.eligible(now(), &location())[0].id, "newer-weak");
        assert!(snapshot.eligible(now() + MAX_AGE, &location()).is_empty());
        let mut tied = snapshot.clone();
        for earthquake in &mut tied.earthquakes {
            earthquake.at = now();
        }
        tied.earthquakes[0].latitude = 1.0;
        assert_eq!(tied.eligible(now(), &location())[0].id, "newer-strong");
        tied.earthquakes[1].magnitude = 6.5;
        assert_eq!(tied.eligible(now(), &location())[0].id, "older-strong");
    }

    #[test]
    fn depth_is_optional_and_negative_reported_depth_is_preserved() {
        let mut unknown = event("unknown-depth", 5.0, 1);
        unknown["geometry"]["coordinates"][2] = Value::Null;
        let mut shallow = event("negative-depth", 5.0, 2);
        shallow["geometry"]["coordinates"][2] = json!(-1.5);
        let snapshot = parse(feed(vec![unknown, shallow])).unwrap();
        assert_eq!(snapshot.earthquakes[0].depth_km, None);
        assert_eq!(snapshot.earthquakes[1].depth_km, Some(-1.5));
        assert!(!compose(&snapshot, now()).unwrap().parts[0]
            .lines
            .iter()
            .any(|line| line.starts_with("DEPTH")));
    }

    #[test]
    fn cards_fit_keep_provider_words_and_expire_at_the_earliest_deadline() {
        let mut snapshot = parse(feed(vec![event("last-minute", 5.3, 7 * 24 * 60 - 1)])).unwrap();
        snapshot.generated_at = now() - Duration::minutes(3);
        let card = compose(&snapshot, now()).unwrap().fit(6, 22);
        assert_eq!(
            card.valid_until_ms,
            Some((now() + Duration::minutes(1)).timestamp_millis())
        );
        assert_eq!(card.parts.len(), 1);
        assert_fits(&card);
        let text = card
            .parts
            .iter()
            .flat_map(|part| &part.lines)
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.contains("52 KM E OF KIMBE PAPUA NEW GUINEA"));
        assert!(text.contains("EARTH MOVED  M5.3"));
        assert!(text.contains("THIS WEEK"));
        assert!(text.contains("LESS THAN 1 MILE AWAY"));
        assert_eq!(card.valid_on.as_deref(), Some("2026-10-13"));
        assert!(compose(&snapshot, now() + Duration::minutes(1)).is_none());
        snapshot.earthquakes[0].at = now();
        assert_eq!(
            compose(&snapshot, now()).unwrap().valid_until_ms,
            Some((snapshot.generated_at + MAX_AGE).timestamp_millis())
        );
        snapshot.generated_at = now();
        snapshot.fetched_at = now() - Duration::minutes(5);
        assert_eq!(
            compose(&snapshot, now()).unwrap().valid_until_ms,
            Some((snapshot.fetched_at + MAX_AGE).timestamp_millis())
        );
    }

    #[test]
    fn empty_or_expired_feed_has_no_card_and_cached_future_fetch_is_rejected() {
        let mut snapshot = parse(feed(vec![])).unwrap();
        assert!(snapshot.is_fresh(now()));
        assert!(compose(&snapshot, now()).is_none());
        snapshot.earthquakes = parse(feed(vec![event("one", 5.0, 1)])).unwrap().earthquakes;
        assert!(compose(&snapshot, now() + MAX_AGE).is_none());
        snapshot.fetched_at = now() + CLOCK_TOLERANCE + Duration::seconds(1);
        assert!(!snapshot.is_fresh(now()));
    }

    #[test]
    fn exact_editorial_filters_include_local_regional_and_worldwide_events() {
        let cases = [
            (2.0, 299.0, true),
            (2.0, 301.0, false),
            (4.5, 1499.0, true),
            (4.5, 1501.0, false),
            (5.9, 10000.0, false),
            (6.0, 10000.0, true),
        ];
        for (magnitude, kilometers, expected) in cases {
            let mut item = event("threshold", magnitude, 1);
            item["geometry"]["coordinates"][1] = json!((kilometers / 6371.0088_f64).to_degrees());
            let snapshot = parse(feed(vec![item])).unwrap();
            assert_eq!(
                !snapshot.eligible(now(), &location()).is_empty(),
                expected,
                "M{magnitude} at {kilometers} km"
            );
        }
    }

    #[test]
    fn distance_direction_and_age_use_home_coordinates_and_local_calendar() {
        let mut snapshot = parse(feed(vec![event("north", 5.0, 1)])).unwrap();
        snapshot.earthquakes[0].latitude = 1.0;
        let mut home = location();
        home.timezone = "America/New_York".into();
        let at: DateTime<Utc> = "2026-10-13T04:30:00Z".parse().unwrap();
        snapshot.fetched_at = at;
        snapshot.generated_at = at;
        for (event_at, label) in [
            ("2026-10-13T04:01:00Z", "EARLIER TODAY"),
            ("2026-10-13T03:59:00Z", "YESTERDAY"),
            ("2026-10-11T03:59:00Z", "THIS WEEK"),
        ] {
            snapshot.earthquakes[0].at = event_at.parse().unwrap();
            let card = Earthquakes
                .compose(&Context {
                    now: at,
                    location: Some(&home),
                    weather: None,
                    alerts: None,
                    earthquakes: Some(&snapshot),
                })
                .unwrap();
            assert!(card.parts[0].lines.contains(&"~69 MI N OF HOME".to_owned()));
            assert_eq!(card.parts[0].lines.last().unwrap(), label);
        }
        let first = compose(&snapshot, at).unwrap();
        snapshot.earthquakes[0].magnitude = 5.7;
        snapshot.earthquakes[0].depth_km = Some(25.0);
        let revised = compose(&snapshot, at).unwrap();
        assert_eq!(first.item_id, revised.item_id);
        assert_ne!(first.parts, revised.parts);
        snapshot.earthquakes[0].latitude = 0.0;
        snapshot.earthquakes[0].longitude = -179.0;
        home.latitude = 0.0;
        home.longitude = 179.0;
        let (distance, bearing) = distance_and_bearing(&home, &snapshot.earthquakes[0]);
        assert!((distance - 222.39).abs() < 0.1);
        assert!((bearing - 90.0).abs() < 0.01);
    }

    #[test]
    fn distances_use_about_two_significant_figures_and_display_omits_prose_punctuation() {
        for (miles, expected) in [
            (1.234, "1.2"),
            (9.99, "10"),
            (42.0, "42"),
            (111.0, "110"),
            (4304.0, "4300"),
            (12434.0, "12000"),
        ] {
            assert_eq!(rounded_miles(miles * 1.609344), expected);
        }
        let mut snapshot = parse(feed(vec![event("precision", 6.7, 1)])).unwrap();
        snapshot.earthquakes[0].place = "A place, with a comma.".into();
        let card = compose(&snapshot, now()).unwrap();
        assert_eq!(card.parts[0].lines[1], "A PLACE WITH A COMMA");
        assert_eq!(card.parts[0].lines[2], "LESS THAN 1 MILE AWAY");
        assert_eq!(snapshot.earthquakes[0].place, "A place, with a comma.");
    }

    fn assert_fits(card: &Card) {
        assert!(!card.parts.is_empty());
        assert!(card.parts.iter().all(|part| part.lines.len() <= 6
            && part
                .lines
                .iter()
                .all(|line| line.graphemes(true).count() <= 22)));
    }

    #[tokio::test]
    #[ignore = "fetches the public USGS past-week feed and writes local evidence"]
    async fn live_usgs_earthquake_feed() {
        let client = Client::builder()
            .user_agent("FlappyBoard/0.1 empirical feed check")
            .build()
            .unwrap();
        let bytes = fetch_bytes(&client).await.unwrap();
        let fetched_at = Utc::now();
        let snapshot = parse_earthquakes(&bytes, fetched_at).unwrap();
        assert!(snapshot.is_fresh(fetched_at));
        let mut home = Location {
            postal_code: "02108".into(),
            latitude: 42.36,
            longitude: -71.06,
            timezone: "America/New_York".into(),
            elevation: 0.0,
        };
        let mut location_case = "public Boston coordinates";
        if snapshot.eligible(fetched_at, &home).is_empty() {
            if let Some(earthquake) = snapshot.earthquakes.first() {
                home.latitude = earthquake.latitude;
                home.longitude = earthquake.longitude;
                home.timezone = "UTC".into();
                location_case = "public location of an observed earthquake";
            }
        }
        let cards: Vec<_> = Earthquakes
            .cards(&Context {
                now: fetched_at,
                location: Some(&home),
                weather: None,
                alerts: None,
                earthquakes: Some(&snapshot),
            })
            .into_iter()
            .map(|card| card.fit(6, 22))
            .collect();
        for card in &cards {
            assert_fits(card);
        }
        assert!(snapshot.earthquakes.is_empty() || !cards.is_empty());
        let directory =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.local/empirical-feeds");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("usgs-earthquakes.geojson"), &bytes).unwrap();
        let report = json!({
            "source": EARTHQUAKE_FEED_URL,
            "fetched_at": fetched_at,
            "generated_at": snapshot.generated_at,
            "response_bytes": bytes.len(),
            "normalized_earthquakes": snapshot.earthquakes.len(),
            "location_case": location_case,
            "public_test_location": home,
            "eligible_earthquakes": snapshot.eligible(fetched_at, &home),
            "cards": cards,
            "board_rows": 6, "board_columns": 22
        });
        std::fs::write(
            directory.join("usgs-earthquakes-report.json"),
            serde_json::to_vec_pretty(&report).unwrap(),
        )
        .unwrap();
        println!(
            "USGS live feed: {} bytes, {} valid earthquakes, generated {}, evidence {}",
            bytes.len(),
            snapshot.earthquakes.len(),
            snapshot.generated_at,
            directory.display()
        );
    }
}
