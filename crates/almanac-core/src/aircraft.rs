use crate::{
    aircraft_history::AircraftObservation,
    model::{Card, Interrupt, InterruptKind, Message},
    providers::{read_response, Location, ProviderError},
    route::RouteQuery,
};
use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;
use unicode_segmentation::UnicodeSegmentation;

const MAX_RESPONSE_BYTES: usize = 1024 * 1024;
const MAX_POSITION_AGE_SECONDS: f64 = 180.0;
const OBSERVATION_LIFETIME_MS: i64 = 15 * 60 * 1000;
const EARTH_RADIUS_M: f64 = 6_371_000.0;
const METERS_PER_NAUTICAL_MILE: f64 = 1852.0;
const SEARCH_RADIUS_NM: u32 = 40;

#[derive(Clone, Debug, Default)]
pub struct AircraftBatch {
    pub events: Vec<Interrupt>,
    pub route_queries: Vec<RouteQuery>,
}

/// Fit an observation while repeating its identity and time on every continuation page.
pub fn fit_card(mut card: Card, rows: usize, columns: usize) -> Card {
    if rows < 3 {
        return card.fit(rows, columns);
    }
    let mut fitted = Vec::new();
    for part in std::mem::take(&mut card.parts) {
        if part.lines.len() <= rows
            && part
                .lines
                .iter()
                .all(|line| line.graphemes(true).count() <= columns)
        {
            fitted.push(part);
            continue;
        }
        let mut source = card.clone();
        if part.lines.len() < 2
            || [part.lines.first().unwrap(), part.lines.last().unwrap()]
                .iter()
                .any(|line| line.graphemes(true).count() > columns)
        {
            source.parts = vec![part];
            fitted.extend(source.fit(rows, columns).parts);
            continue;
        }
        let identity = part.lines.first().unwrap().clone();
        let observation = part.lines.last().unwrap().clone();
        source.parts = vec![Message {
            id: part.id,
            lines: part.lines[1..part.lines.len() - 1].to_vec(),
            cells: vec![],
        }];
        for mut page in source.fit(rows - 2, columns).parts {
            page.lines.insert(0, identity.clone());
            page.lines.push(observation.clone());
            fitted.push(page);
        }
    }
    card.parts = fitted;
    card
}

#[derive(Deserialize)]
struct Response {
    now: f64,
    ac: Vec<serde_json::Value>,
    msg: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Altitude {
    Feet(f64),
    State(String),
}

#[derive(Deserialize)]
struct Position {
    lat: f64,
    lon: f64,
    seen_pos: f64,
}

#[derive(Deserialize)]
struct Aircraft {
    hex: String,
    #[serde(rename = "type")]
    source: Option<String>,
    category: Option<String>,
    flight: Option<String>,
    r: Option<String>,
    t: Option<String>,
    lat: Option<f64>,
    lon: Option<f64>,
    seen_pos: Option<f64>,
    #[serde(rename = "lastPosition")]
    last_position: Option<Position>,
    alt_geom: Option<f64>,
    alt_baro: Option<Altitude>,
    gs: Option<f64>,
    track: Option<f64>,
}

/// ADSB.lol v2 timestamps are milliseconds; seen_pos is seconds before that timestamp.
/// Altitudes are feet, ground speed is knots, and track is the direction of travel.
/// Route lookups are returned separately so the coordinator can budget and cache them.
pub async fn fetch_aircraft(
    client: &Client,
    location: &Location,
) -> Result<AircraftBatch, ProviderError> {
    location.validate()?;
    let response = client
        .get(format!(
            "https://api.adsb.lol/v2/point/{}/{}/{SEARCH_RADIUS_NM}",
            location.latitude, location.longitude,
        ))
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(|_| {
            "Aircraft refresh could not connect. Other channels remain available.".to_string()
        })?;
    parse_aircraft(
        &read_response(response, MAX_RESPONSE_BYTES).await?,
        location,
        Utc::now().timestamp_millis(),
    )
    .map_err(Into::into)
}

pub(crate) fn parse_aircraft(
    bytes: &[u8],
    location: &Location,
    now_ms: i64,
) -> Result<AircraftBatch, String> {
    location.validate()?;
    if bytes.len() > MAX_RESPONSE_BYTES {
        return Err("Aircraft response exceeded the size limit.".into());
    }
    let response: Response = serde_json::from_slice(bytes)
        .map_err(|_| "Aircraft provider returned an invalid response.".to_string())?;
    if !response.now.is_finite()
        || response.now < 0.0
        || response.now > now_ms as f64 + 15_000.0
        || response.ac.len() > 2048
        || response
            .msg
            .as_deref()
            .is_some_and(|message| !message.eq_ignore_ascii_case("No error"))
    {
        return Err("Aircraft provider returned unusable data.".into());
    }
    let mut batch = AircraftBatch::default();
    if now_ms as f64 - response.now > MAX_POSITION_AGE_SECONDS * 1000.0 {
        return Ok(batch);
    }
    for value in response.ac {
        if let Some((event, query)) = serde_json::from_value::<Aircraft>(value)
            .ok()
            .and_then(|aircraft| candidate(aircraft, response.now, location, now_ms))
        {
            batch.events.push(event);
            batch.route_queries.extend(query);
        }
    }
    Ok(batch)
}

fn finite(value: f64, min: f64, max: f64) -> Option<f64> {
    (value.is_finite() && (min..=max).contains(&value)).then_some(value)
}

fn identifier(value: Option<&str>, max_len: usize) -> Option<String> {
    let value = value?.trim();
    if value.is_empty()
        || value.len() > max_len
        || !value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b' ' | b'-'))
    {
        return None;
    }
    Some(value.to_ascii_uppercase())
}

// Spherical distance/bearing keeps longitude wrap and high latitudes well behaved.
fn local_position(location: &Location, lat: f64, lon: f64) -> (f64, f64) {
    let lat0 = location.latitude.to_radians();
    let lat1 = lat.to_radians();
    let delta_lat = lat1 - lat0;
    let delta_lon = (lon - location.longitude).to_radians();
    let haversine = ((delta_lat / 2.0).sin().powi(2)
        + lat0.cos() * lat1.cos() * (delta_lon / 2.0).sin().powi(2))
    .clamp(0.0, 1.0);
    let distance = 2.0 * EARTH_RADIUS_M * haversine.sqrt().atan2((1.0 - haversine).sqrt());
    let bearing = (delta_lon.sin() * lat1.cos())
        .atan2(lat0.cos() * lat1.sin() - lat0.sin() * lat1.cos() * delta_lon.cos());
    (distance * bearing.sin(), distance * bearing.cos())
}

/// ADS-B emitter category first, then the ICAO type designator; airplanes are the default.
fn aircraft_icon(category: Option<&str>, aircraft_type: Option<&str>) -> &'static str {
    match (category, aircraft_type) {
        (Some("A7"), _) => "🚁",
        (Some("B2"), _) | (_, Some("BALL")) => "🎈",
        (Some("B3"), _) => "🪂",
        _ => "✈️",
    }
}

/// Direction of travel as one arrow cell.
fn heading_arrow(track: f64) -> &'static str {
    ["⬆️", "↗️", "➡️", "↘️", "⬇️", "↙️", "⬅️", "↖️"][((track / 45.0).round() as usize) % 8]
}

fn candidate(
    aircraft: Aircraft,
    provider_now_ms: f64,
    location: &Location,
    now_ms: i64,
) -> Option<(Interrupt, Option<RouteQuery>)> {
    // Non-ICAO addresses are used by real aircraft, including anonymized ADS-B and TIS-B.
    let hex = aircraft.hex.strip_prefix('~').unwrap_or(&aircraft.hex);
    if hex.len() != 6
        || !hex.bytes().all(|c| c.is_ascii_hexdigit())
        || aircraft.source.as_deref() == Some("adsb_icao_nt")
        || aircraft
            .category
            .as_deref()
            .is_some_and(|category| category.starts_with('C'))
        || matches!(&aircraft.alt_baro, Some(Altitude::State(state)) if state.eq_ignore_ascii_case("ground"))
    {
        return None;
    }
    let id = aircraft.hex.to_ascii_lowercase();
    let position = match (aircraft.lat, aircraft.lon, aircraft.seen_pos) {
        (Some(lat), Some(lon), Some(seen_pos)) => Position { lat, lon, seen_pos },
        _ => aircraft.last_position?,
    };
    finite(position.lat, -90.0, 90.0)?;
    finite(position.lon, -180.0, 180.0)?;
    finite(position.seen_pos, 0.0, MAX_POSITION_AGE_SECONDS)?;
    let observed_at_ms = (provider_now_ms - position.seen_pos * 1000.0).round() as i64;
    finite(
        (now_ms as f64 - observed_at_ms as f64) / 1000.0,
        -15.0,
        MAX_POSITION_AGE_SECONDS,
    )?;
    let (east, north) = local_position(location, position.lat, position.lon);
    let distance_m = east.hypot(north);
    if distance_m > f64::from(SEARCH_RADIUS_NM) * METERS_PER_NAUTICAL_MILE + 100.0 {
        return None;
    }

    let callsign = identifier(aircraft.flight.as_deref(), 16);
    let registration = identifier(aircraft.r.as_deref(), 16);
    let aircraft_type = identifier(aircraft.t.as_deref(), 8);
    let altitude = match aircraft.alt_baro {
        Some(Altitude::Feet(alt)) => finite(alt, -1500.0, 100_000.0),
        _ => None,
    }
    .map(|alt| (alt, "BARO"))
    .or_else(|| {
        aircraft
            .alt_geom
            .and_then(|alt| finite(alt, -1500.0, 100_000.0))
            .map(|alt| (alt, "GNSS"))
    });
    let speed_knots = aircraft.gs.and_then(|speed| finite(speed, 0.0, 1500.0));
    let track_degrees = aircraft.track.and_then(|track| finite(track, 0.0, 360.0));
    let richness = i32::from(callsign.is_some())
        + i32::from(registration.is_some())
        + i32::from(aircraft_type.is_some());
    // ADS-B broadcasts a callsign, which is not necessarily a marketed flight number.
    let mut lines = Vec::new();
    let identity = callsign
        .as_deref()
        .or(registration.as_deref())
        .unwrap_or("NEARBY AIRCRAFT");
    let icon = aircraft_icon(aircraft.category.as_deref(), aircraft_type.as_deref());
    let mut identity_line = format!("{icon} {identity}");
    let mut type_shown = false;
    if let Some(aircraft_type) = &aircraft_type {
        let combined = format!("{identity_line}  {aircraft_type}");
        if combined.graphemes(true).count() <= 22 {
            identity_line = combined;
            type_shown = true;
        }
    }
    lines.push(identity_line);
    let mut motion = Vec::new();
    if let Some((altitude_ft, datum)) = altitude {
        // Barometric and GNSS ellipsoid altitude are not height above the observer.
        let rounded_ft = ((altitude_ft / 100.0).round() * 100.0) as i64;
        let suffix = if datum == "GNSS" { " GNSS" } else { "" };
        motion.push(format!("~{rounded_ft} FT{suffix}"));
    }
    if let Some(speed) = speed_knots {
        let mph = (speed * METERS_PER_NAUTICAL_MILE / 1609.344 / 10.0).round() * 10.0;
        motion.push(match track_degrees {
            Some(track) => format!("~{mph:.0} MPH {}", heading_arrow(track)),
            None => format!("~{mph:.0} MPH"),
        });
    } else if let Some(track) = track_degrees {
        motion.push(format!("HEADING {}", heading_arrow(track)));
    }
    let joined = motion.join(" ");
    if joined.graphemes(true).count() <= 22 {
        if !joined.is_empty() {
            lines.push(joined);
        }
    } else {
        lines.extend(motion);
    }
    if let Some(aircraft_type) = aircraft_type.as_ref().filter(|_| !type_shown) {
        lines.push(format!("TYPE {aircraft_type}"));
    }
    if let Some(registration) = registration.as_ref().filter(|_| callsign.is_some()) {
        lines.push(format!("REG {registration}"));
    }
    let observed_at = DateTime::from_timestamp_millis(observed_at_ms)?;
    let timezone: Tz = location.timezone.parse().ok()?;
    lines.push(format!(
        "SEEN {}",
        observed_at.with_timezone(&timezone).format("%H:%M")
    ));
    let query = callsign
        .clone()
        .filter(|callsign| callsign.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        .map(|callsign| RouteQuery {
            event_id: id.clone(),
            callsign,
            latitude: position.lat,
            longitude: position.lon,
        });
    let item_id = format!("aircraft:{id}");
    Some((
        Interrupt {
            kind: InterruptKind::Aircraft,
            event_id: id.clone(),
            // An entertainment queue may be late; the source observation never becomes newer.
            valid_until_ms: observed_at_ms.saturating_add(OBSERVATION_LIFETIME_MS),
            event_at_ms: observed_at_ms,
            score: ((f64::from(SEARCH_RADIUS_NM) - distance_m / METERS_PER_NAUTICAL_MILE) * 100.0)
                .round() as i32
                * 10
                + richness,
            card: Card {
                channel_id: "aircraft".into(),
                item_id: item_id.clone(),
                parts: vec![Message {
                    id: item_id,
                    lines,
                    cells: vec![],
                }],
                dwell_ms: 45_000,
                valid_on: None,
                valid_until_ms: None,
            },
            aircraft: Some(AircraftObservation {
                event_id: id,
                observed_at_ms,
                timezone: location.timezone.clone(),
                callsign,
                registration,
                aircraft_type,
                source: aircraft.source.filter(|source| {
                    !source.is_empty()
                        && source.len() <= 32
                        && source
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
                }),
                category: identifier(aircraft.category.as_deref(), 8),
                latitude: position.lat,
                longitude: position.lon,
                distance_nm: distance_m / METERS_PER_NAUTICAL_MILE,
                altitude_ft: altitude.map(|(feet, _)| feet),
                altitude_datum: altitude.map(|(_, datum)| datum.into()),
                groundspeed_knots: speed_knots,
                track_degrees,
                listed_route: None,
            }),
        },
        query,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use unicode_segmentation::UnicodeSegmentation;

    const NOW: i64 = 1_790_000_000_000;

    fn observer() -> Location {
        Location {
            postal_code: "00000".into(),
            latitude: 0.0,
            longitude: 0.0,
            timezone: "UTC".into(),
            elevation: 0.0,
        }
    }

    fn nearby() -> Value {
        json!({"hex":"AbCd12", "type":"adsb_icao", "flight":"TEST123 ", "r":"N123AB", "t":"A320",
            "lat":0.0, "lon":(11112.0 / EARTH_RADIUS_M).to_degrees(), "seen_pos":0.0,
            "alt_geom":10000, "alt_baro":9500, "gs":360.0, "track":270.0})
    }

    fn parse(aircraft: Vec<Value>, location: &Location, now: i64) -> AircraftBatch {
        parse_aircraft(
            &serde_json::to_vec(&json!({"now":NOW,"msg":"No error","ac":aircraft})).unwrap(),
            location,
            now,
        )
        .unwrap()
    }

    #[test]
    fn nearby_observation_preserves_all_available_identity_and_units() {
        let batch = parse(vec![nearby()], &observer(), NOW);
        let event = &batch.events[0];
        assert_eq!(event.event_id, "abcd12");
        assert_eq!(event.event_at_ms, NOW);
        assert_eq!(event.valid_until_ms, NOW + OBSERVATION_LIFETIME_MS);
        assert_eq!(event.card.dwell_ms, 45_000);
        assert_eq!(
            event.card.parts[0].lines,
            vec![
                "✈️ TEST123  A320",
                "~9500 FT ~410 MPH ⬅️",
                "REG N123AB",
                "SEEN 14:13"
            ]
        );
        assert_eq!(batch.route_queries[0].event_id, "abcd12");
        assert_eq!(batch.route_queries[0].callsign, "TEST123");
        assert!(!serde_json::to_string(&event.card)
            .unwrap()
            .contains("latitude"));
        let observation = event.aircraft.as_ref().unwrap();
        assert_eq!(observation.event_id, event.event_id);
        assert_eq!(observation.observed_at_ms, NOW);
        assert_eq!(observation.timezone, "UTC");
        assert_eq!(observation.callsign.as_deref(), Some("TEST123"));
        assert_eq!(observation.registration.as_deref(), Some("N123AB"));
        assert_eq!(observation.aircraft_type.as_deref(), Some("A320"));
        assert_eq!(observation.source.as_deref(), Some("adsb_icao"));
        assert_eq!(observation.altitude_ft, Some(9500.0));
        assert_eq!(observation.altitude_datum.as_deref(), Some("BARO"));
        assert_eq!(observation.groundspeed_knots, Some(360.0));
        assert_eq!(observation.track_degrees, Some(270.0));
        assert!((observation.distance_nm - 6.0).abs() < 0.000001);
        assert!(observation.listed_route.is_none());
    }

    #[test]
    fn history_metadata_preserves_unrounded_values_and_omits_invalid_optional_values() {
        let mut record = nearby();
        record["alt_baro"] = json!(9531.25);
        record["gs"] = json!(360.125);
        record["track"] = json!(270.25);
        record["category"] = json!("A3");
        let event = parse(vec![record.clone()], &observer(), NOW)
            .events
            .remove(0);
        let observation = event.aircraft.unwrap();
        assert_eq!(observation.altitude_ft, Some(9531.25));
        assert_eq!(observation.groundspeed_knots, Some(360.125));
        assert_eq!(observation.track_degrees, Some(270.25));
        assert_eq!(observation.category.as_deref(), Some("A3"));
        assert!(event.card.parts[0]
            .lines
            .contains(&"~9500 FT ~410 MPH ⬅️".into()));
        record["alt_baro"] = json!(100001);
        record["alt_geom"] = Value::Null;
        record["gs"] = json!(-1);
        record["track"] = json!(361);
        record["type"] = json!("invalid source");
        let observation = parse(vec![record], &observer(), NOW)
            .events
            .remove(0)
            .aircraft
            .unwrap();
        assert!(observation.altitude_ft.is_none());
        assert!(observation.altitude_datum.is_none());
        assert!(observation.groundspeed_knots.is_none());
        assert!(observation.track_degrees.is_none());
        assert!(observation.source.is_none());
    }

    #[test]
    fn age_and_local_observation_time_survive_delayed_display() {
        let mut aircraft = nearby();
        aircraft["seen_pos"] = json!(120);
        let mut location = observer();
        location.timezone = "America/New_York".into();
        let event = parse(vec![aircraft.clone()], &location, NOW)
            .events
            .remove(0);
        assert_eq!(event.event_at_ms, NOW - 120_000);
        assert_eq!(
            event.valid_until_ms,
            NOW - 120_000 + OBSERVATION_LIFETIME_MS
        );
        assert_eq!(event.card.parts[0].lines.last().unwrap(), "SEEN 10:11");
        let delayed = parse(vec![aircraft], &location, NOW + 30_000)
            .events
            .remove(0);
        assert_eq!(delayed.valid_until_ms, event.valid_until_ms);
        assert!(parse(vec![nearby()], &location, NOW + 181_000)
            .events
            .is_empty());
    }

    #[test]
    fn rotorcraft_private_military_and_non_icao_aircraft_are_not_overhead_gated() {
        let mut records = Vec::new();
        for (hex, kind, category, callsign) in [
            ("000001", "H135", "A7", "MED1"),
            ("000002", "C172", "A1", "N123AB"),
            ("000003", "C130", "A5", "RCH123"),
            ("~000004", "H60", "A7", "RESCUE1"),
        ] {
            let mut aircraft = nearby();
            aircraft["hex"] = json!(hex);
            aircraft["flight"] = json!(callsign);
            aircraft["t"] = json!(kind);
            aircraft["category"] = json!(category);
            aircraft["lat"] = json!(0.3);
            aircraft["track"] = json!(90);
            aircraft["alt_baro"] = json!(500);
            records.push(aircraft);
        }
        let events = parse(records, &observer(), NOW).events;
        assert_eq!(events.len(), 4);
        assert_eq!(events[3].event_id, "~000004");
        assert!(events.iter().all(|event| event.event_at_ms == NOW));
    }

    #[test]
    fn icon_follows_emitter_category_then_type() {
        for (category, aircraft_type, icon) in [
            (json!("A7"), json!("R44"), "🚁"),
            (json!("B2"), Value::Null, "🎈"),
            (Value::Null, json!("BALL"), "🎈"),
            (json!("B3"), Value::Null, "🪂"),
            (json!("A3"), json!("A320"), "✈️"),
        ] {
            let mut aircraft = nearby();
            aircraft["category"] = category;
            aircraft["t"] = aircraft_type;
            let event = parse(vec![aircraft], &observer(), NOW).events.remove(0);
            assert!(event.card.parts[0].lines[0].starts_with(icon));
        }
    }

    #[test]
    fn barometric_and_gnss_altitude_are_not_observer_relative_height() {
        let mut location = observer();
        location.elevation = 3000.0;
        let event = parse(vec![nearby()], &location, NOW).events.remove(0);
        assert!(event.card.parts[0]
            .lines
            .contains(&"~9500 FT ~410 MPH ⬅️".into()));
        let mut aircraft = nearby();
        aircraft["alt_baro"] = Value::Null;
        let event = parse(vec![aircraft], &location, NOW).events.remove(0);
        assert!(event.card.parts[0].lines.contains(&"~10000 FT GNSS".into()));
    }

    #[test]
    fn all_base_fields_fit_six_by_twenty_two_at_validated_limits() {
        let mut aircraft = nearby();
        aircraft["flight"] = json!("1234567890ABCDEF");
        aircraft["r"] = json!("ZYXWVUTSRQPONMLK");
        aircraft["t"] = json!("LONGTYPE");
        aircraft["gs"] = json!(1500);
        aircraft["track"] = json!(225);
        for altitude in [-1500, 200, 100000] {
            aircraft["alt_baro"] = json!(altitude);
            let event = parse(vec![aircraft.clone()], &observer(), NOW)
                .events
                .remove(0);
            assert_eq!(event.card.parts.len(), 1);
            let lines = &event.card.parts[0].lines;
            assert!(lines.len() <= 6);
            assert!(lines.iter().all(|line| line.graphemes(true).count() <= 22));
            assert_eq!(lines[0], "✈️ 1234567890ABCDEF");
            assert!(lines.contains(&"TYPE LONGTYPE".into()));
            assert!(lines.contains(&"REG ZYXWVUTSRQPONMLK".into()));
            assert!(lines.iter().any(|line| line.ends_with("~1730 MPH ↙️")));
        }
    }

    #[test]
    fn small_grid_repeats_identity_and_time_while_wide_grid_keeps_one_page() {
        let mut card = parse(vec![nearby()], &observer(), NOW)
            .events
            .remove(0)
            .card;
        card.parts[0].lines.insert(1, "LISTED BOS → LAX".into());
        assert_eq!(fit_card(card.clone(), 6, 22), card);
        let fitted = fit_card(card.clone(), 4, 22);
        assert_eq!(fitted.parts.len(), 2);
        for part in &fitted.parts {
            assert_eq!(part.lines.first().unwrap(), "✈️ TEST123  A320");
            assert_eq!(part.lines.last().unwrap(), "SEEN 14:13");
            assert!(part.lines.len() <= 4);
            assert!(part
                .lines
                .iter()
                .all(|line| line.graphemes(true).count() <= 22));
        }
        assert_eq!(fit_card(fitted.clone(), 4, 22), fitted);
        assert_eq!(fit_card(card.clone(), 8, 32), card);
        assert_eq!(
            fitted.parts[1].lines,
            vec!["✈️ TEST123  A320", "REG N123AB", "SEEN 14:13"]
        );
    }

    #[test]
    fn unavailable_fields_do_not_exclude_aircraft_or_invent_facts() {
        let aircraft = json!({"hex":"ABC123","lat":0.0,"lon":0.0,"seen_pos":20,"track":360});
        let batch = parse(vec![aircraft], &observer(), NOW);
        assert_eq!(
            batch.events[0].card.parts[0].lines,
            vec!["✈️ NEARBY AIRCRAFT", "HEADING ⬆️", "SEEN 14:13"]
        );
        assert!(batch.route_queries.is_empty());
    }

    #[test]
    fn stale_surface_invalid_position_and_out_of_region_records_are_rejected() {
        let mut records = Vec::new();
        for (key, value) in [
            ("seen_pos", json!(181)),
            ("lat", Value::Null),
            ("alt_baro", json!("ground")),
            ("type", json!("adsb_icao_nt")),
            ("category", json!("C1")),
            ("lat", json!(2.0)),
            ("hex", json!("nothex")),
        ] {
            let mut aircraft = nearby();
            aircraft[key] = value;
            records.push(aircraft);
        }
        assert!(parse(records, &observer(), NOW).events.is_empty());
    }

    #[test]
    fn last_position_and_valid_records_survive_a_malformed_neighbor() {
        let mut aircraft = nearby();
        aircraft["lastPosition"] =
            json!({"lat":aircraft["lat"],"lon":aircraft["lon"],"seen_pos":30});
        aircraft["lat"] = Value::Null;
        aircraft["lon"] = Value::Null;
        aircraft["seen_pos"] = Value::Null;
        let batch = parse(vec![json!({"hex":false}), aircraft], &observer(), NOW);
        assert_eq!(batch.events.len(), 1);
        assert_eq!(batch.events[0].event_at_ms, NOW - 30_000);
    }

    #[test]
    fn scoring_prefers_nearer_then_more_identifiable_aircraft() {
        let rich = nearby();
        let mut bare = rich.clone();
        bare["flight"] = Value::Null;
        bare["r"] = Value::Null;
        bare["t"] = Value::Null;
        let mut farther = rich.clone();
        farther["lat"] = json!(0.2);
        let events = parse(vec![rich, bare, farther], &observer(), NOW).events;
        assert!(events[0].score > events[1].score);
        assert!(events[1].score > events[2].score);
    }

    #[test]
    fn future_time_oversized_and_error_payloads_are_rejected() {
        assert!(parse_aircraft(br#"{"now":1790000060000,"ac":[]}"#, &observer(), NOW).is_err());
        assert!(parse_aircraft(
            br#"{"now":1790000000000,"msg":"Failure","ac":[]}"#,
            &observer(),
            NOW
        )
        .is_err());
        assert!(parse_aircraft(&vec![b' '; MAX_RESPONSE_BYTES + 1], &observer(), NOW).is_err());
    }

    #[test]
    fn antimeridian_uses_short_distance() {
        let mut location = observer();
        location.latitude = 60.0;
        location.longitude = 179.999;
        let (east, north) = local_position(&location, 60.0, -179.999);
        assert!((east - 111.2).abs() < 1.0);
        assert!(north.abs() < 1.0);
    }

    #[tokio::test]
    #[ignore = "live public-coordinate API smoke test; requires network"]
    async fn live_regional_aircraft() {
        let client = Client::builder()
            .user_agent("FlappyBoard/0.1 (personal ambient display)")
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap();
        let location = match std::env::var("FLAPPY_SMOKE_ZIP") {
            Ok(zip) => crate::providers::resolve_zip(&client, &zip).await.unwrap(),
            Err(_) => observer(),
        };
        let batch = fetch_aircraft(&client, &location).await.unwrap();
        println!(
            "Regional aircraft read succeeded; {} nearby observations.",
            batch.events.len()
        );
        assert!(batch
            .events
            .iter()
            .all(|event| event.kind == InterruptKind::Aircraft));
    }
}
