use crate::{model::Card, route::ListedRoute};
use chrono::{DateTime, NaiveDate};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

/// Validated provider values before display rounding or pagination.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AircraftObservation {
    pub event_id: String,
    pub observed_at_ms: i64,
    pub timezone: String,
    pub callsign: Option<String>,
    pub registration: Option<String>,
    pub aircraft_type: Option<String>,
    pub source: Option<String>,
    pub category: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub distance_nm: f64,
    pub altitude_ft: Option<f64>,
    pub altitude_datum: Option<String>,
    pub groundspeed_knots: Option<f64>,
    pub track_degrees: Option<f64>,
    pub listed_route: Option<ListedRoute>,
}

impl AircraftObservation {
    pub(crate) fn local_date(&self) -> Result<String, String> {
        let hex = self.event_id.strip_prefix('~').unwrap_or(&self.event_id);
        if hex.len() != 6
            || !hex.bytes().all(|byte| byte.is_ascii_hexdigit())
            || self.callsign.as_ref().is_some_and(|value| value.is_empty())
            || !self.latitude.is_finite()
            || !(-90.0..=90.0).contains(&self.latitude)
            || !self.longitude.is_finite()
            || !(-180.0..=180.0).contains(&self.longitude)
            || !self.distance_nm.is_finite()
            || self.distance_nm < 0.0
            || self
                .altitude_ft
                .is_some_and(|value| !value.is_finite() || !(-1500.0..=100_000.0).contains(&value))
            || self
                .groundspeed_knots
                .is_some_and(|value| !value.is_finite() || !(0.0..=1500.0).contains(&value))
            || self
                .track_degrees
                .is_some_and(|value| !value.is_finite() || !(0.0..=360.0).contains(&value))
            || !matches!(
                (self.altitude_ft, self.altitude_datum.as_deref()),
                (None, None) | (Some(_), Some("BARO" | "GNSS"))
            )
        {
            return Err("Invalid aircraft observation.".into());
        }
        let observed_at = DateTime::from_timestamp_millis(self.observed_at_ms)
            .ok_or_else(|| "Invalid aircraft observation time.".to_string())?;
        let timezone: Tz = self
            .timezone
            .parse()
            .map_err(|_| "Invalid aircraft observation timezone.".to_string())?;
        let date = observed_at
            .with_timezone(&timezone)
            .format("%Y-%m-%d")
            .to_string();
        validate_date(&date)?;
        Ok(date)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AircraftHistoryRecord {
    pub first_seen_at_ms: i64,
    pub last_seen_at_ms: i64,
    pub observation: AircraftObservation,
    pub card: Card,
    pub shown_at_ms: Option<i64>,
    pub shown_observation: Option<AircraftObservation>,
    pub shown_card: Option<Card>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DailyAircraftHistory {
    pub format_version: u32,
    pub date: String,
    pub entries: Vec<AircraftHistoryRecord>,
    pub total_count: usize,
    pub shown_count: usize,
    pub not_shown_count: usize,
}

pub(crate) fn validate_date(date: &str) -> Result<(), String> {
    let valid = date.len() == 10
        && date.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 4 | 7) {
                byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        })
        && NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok();
    if valid {
        Ok(())
    } else {
        Err("Aircraft history date must be a valid YYYY-MM-DD date.".into())
    }
}
