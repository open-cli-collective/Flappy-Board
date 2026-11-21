use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use reqwest::{
    header::{HeaderMap, RETRY_AFTER},
    Client, StatusCode,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fmt, time::Duration};

const MAX_RESPONSE_BYTES: usize = 512 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderError {
    pub message: String,
    pub retry_after_seconds: Option<u64>,
}

impl fmt::Display for ProviderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl From<String> for ProviderError {
    fn from(message: String) -> Self {
        Self {
            message,
            retry_after_seconds: None,
        }
    }
}

impl From<&str> for ProviderError {
    fn from(message: &str) -> Self {
        message.to_owned().into()
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Location {
    pub postal_code: String,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
    pub elevation: f64,
}

impl Location {
    pub fn validate(&self) -> Result<(), String> {
        validate_zip(&self.postal_code)?;
        if !self.latitude.is_finite()
            || !(-90.0..=90.0).contains(&self.latitude)
            || !self.longitude.is_finite()
            || !(-180.0..=180.0).contains(&self.longitude)
            || !self.elevation.is_finite()
            || !(-500.0..=9000.0).contains(&self.elevation)
            || self.timezone.parse::<Tz>().is_err()
        {
            return Err(
                "Location needs valid coordinates, elevation and an IANA time zone.".into(),
            );
        }
        Ok(())
    }
}

fn validate_zip(postal_code: &str) -> Result<(), String> {
    if postal_code.len() != 5 || !postal_code.bytes().all(|c| c.is_ascii_digit()) {
        return Err("Enter a five-digit US ZIP code, keeping any leading zeroes.".into());
    }
    Ok(())
}

#[derive(Deserialize)]
struct GeocodingResponse {
    #[serde(default)]
    results: Vec<GeocodingResult>,
}

#[derive(Deserialize)]
struct GeocodingResult {
    country_code: Option<String>,
    #[serde(default)]
    postcodes: Vec<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    timezone: Option<String>,
    elevation: Option<f64>,
}

pub async fn resolve_zip(client: &Client, postal_code: &str) -> Result<Location, ProviderError> {
    validate_zip(postal_code)?;
    let response = client
        .get("https://geocoding-api.open-meteo.com/v1/search")
        .query(&[
            ("name", postal_code),
            ("countryCode", "US"),
            ("count", "100"),
            ("language", "en"),
            ("format", "json"),
        ])
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(|_| {
            "Could not reach location lookup. Check the connection and retry.".to_string()
        })?;
    parse_location(
        &read_response(response, MAX_RESPONSE_BYTES).await?,
        postal_code,
    )
    .map_err(Into::into)
}

fn parse_location(bytes: &[u8], postal_code: &str) -> Result<Location, String> {
    validate_zip(postal_code)?;
    let response: GeocodingResponse = serde_json::from_slice(bytes)
        .map_err(|_| "Location lookup returned an invalid response. Retry later.".to_string())?;
    for result in response.results {
        if result.country_code.as_deref() != Some("US")
            || !result.postcodes.iter().any(|code| code == postal_code)
        {
            continue;
        }
        if let (Some(latitude), Some(longitude), Some(timezone)) =
            (result.latitude, result.longitude, result.timezone)
        {
            let location = Location {
                postal_code: postal_code.into(),
                latitude,
                longitude,
                timezone,
                elevation: result.elevation.unwrap_or(0.0),
            };
            if location.validate().is_ok() {
                return Ok(location);
            }
        }
    }
    Err("No usable exact US ZIP match was found. Check the five-digit ZIP and retry.".into())
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct WeatherSnapshot {
    pub fetched_at: DateTime<Utc>,
    pub observed_at: Option<DateTime<Utc>>,
    pub current: Option<CurrentWeather>,
    pub hourly: Vec<HourlyWeather>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CurrentWeather {
    pub temperature_c: Option<f64>,
    pub apparent_temperature_c: Option<f64>,
    pub wind_speed_mph: Option<f64>,
    pub wind_direction_deg: Option<f64>,
    pub weather_code: Option<u16>,
    pub is_day: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct HourlyWeather {
    pub at: DateTime<Utc>,
    pub temperature_c: Option<f64>,
    pub weather_code: Option<u16>,
    pub is_day: Option<bool>,
}

#[derive(Deserialize, Default)]
struct ForecastResponse {
    current: Option<RawCurrent>,
    hourly: Option<RawHourly>,
    #[serde(default)]
    current_units: HashMap<String, String>,
    #[serde(default)]
    hourly_units: HashMap<String, String>,
}

#[derive(Deserialize)]
struct RawCurrent {
    time: Option<i64>,
    temperature_2m: Option<f64>,
    apparent_temperature: Option<f64>,
    wind_speed_10m: Option<f64>,
    wind_direction_10m: Option<f64>,
    weather_code: Option<u16>,
    is_day: Option<u8>,
}

#[derive(Deserialize)]
struct RawHourly {
    time: Vec<i64>,
    #[serde(default)]
    temperature_2m: Vec<Option<f64>>,
    #[serde(default)]
    weather_code: Vec<Option<u16>>,
    #[serde(default)]
    is_day: Vec<Option<u8>>,
}

pub async fn fetch_weather(
    client: &Client,
    location: &Location,
) -> Result<WeatherSnapshot, ProviderError> {
    location.validate()?;
    let response = client
        .get("https://api.open-meteo.com/v1/forecast")
        .query(&[
            ("latitude", location.latitude.to_string()),
            ("longitude", location.longitude.to_string()),
            ("current", "temperature_2m,apparent_temperature,weather_code,is_day,wind_speed_10m,wind_direction_10m".into()),
            ("hourly", "temperature_2m,weather_code,is_day".into()),
            ("temperature_unit", "celsius".into()),
            ("wind_speed_unit", "mph".into()),
            ("timeformat", "unixtime".into()),
            ("timezone", "UTC".into()),
            ("forecast_hours", "24".into()),
        ])
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(|_| "Weather refresh could not connect. Cached content remains available.".to_string())?;
    parse_weather(
        &read_response(response, MAX_RESPONSE_BYTES).await?,
        Utc::now(),
    )
    .map_err(Into::into)
}

pub(crate) async fn read_response(
    mut response: reqwest::Response,
    max_bytes: usize,
) -> Result<Vec<u8>, ProviderError> {
    if !response.status().is_success() {
        return Err(status_error(
            response.status(),
            response.headers(),
            Utc::now(),
        ));
    }
    if response
        .content_length()
        .is_some_and(|length| length > max_bytes as u64)
    {
        return Err("Provider response exceeded the size limit.".into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Provider response was interrupted. Retry later.".to_string())?
    {
        if bytes.len().saturating_add(chunk.len()) > max_bytes {
            return Err("Provider response exceeded the size limit.".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

fn status_error(status: StatusCode, headers: &HeaderMap, now: DateTime<Utc>) -> ProviderError {
    ProviderError {
        message: format!(
            "Provider request returned HTTP {}. Retry later.",
            status.as_u16()
        ),
        retry_after_seconds: headers
            .get(RETRY_AFTER)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| retry_after(value, now)),
    }
}

fn retry_after(value: &str, now: DateTime<Utc>) -> Option<u64> {
    let value = value.trim();
    if !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()) {
        // Never shorten a provider's delay; the runtime must also use saturating time arithmetic.
        return Some(value.parse().unwrap_or(u64::MAX));
    }
    let deadline = DateTime::parse_from_rfc2822(value).ok()?;
    let milliseconds = deadline
        .signed_duration_since(now)
        .num_milliseconds()
        .max(0) as u64;
    Some(milliseconds.saturating_add(999) / 1000)
}

fn bounded(value: Option<f64>, min: f64, max: f64) -> Option<f64> {
    value.filter(|v| v.is_finite() && (min..=max).contains(v))
}

fn is_day(value: Option<u8>) -> Option<bool> {
    match value {
        Some(0) => Some(false),
        Some(1) => Some(true),
        _ => None,
    }
}

fn check_unit(
    units: &HashMap<String, String>,
    key: &str,
    expected: &str,
    present: bool,
) -> Result<(), String> {
    if present && units.get(key).map(String::as_str) != Some(expected) {
        return Err("Weather response used unexpected units.".into());
    }
    Ok(())
}

pub(crate) fn parse_weather(
    bytes: &[u8],
    fetched_at: DateTime<Utc>,
) -> Result<WeatherSnapshot, String> {
    let raw: ForecastResponse = serde_json::from_slice(bytes)
        .map_err(|_| "Weather provider returned an invalid response.".to_string())?;
    let mut snapshot = WeatherSnapshot {
        fetched_at,
        observed_at: None,
        current: None,
        hourly: Vec::new(),
    };
    if let Some(current) = raw.current {
        for (key, unit, present) in [
            ("time", "unixtime", current.time.is_some()),
            ("temperature_2m", "°C", current.temperature_2m.is_some()),
            (
                "apparent_temperature",
                "°C",
                current.apparent_temperature.is_some(),
            ),
            ("wind_speed_10m", "mp/h", current.wind_speed_10m.is_some()),
            (
                "wind_direction_10m",
                "°",
                current.wind_direction_10m.is_some(),
            ),
        ] {
            check_unit(&raw.current_units, key, unit, present)?;
        }
        snapshot.observed_at = current
            .time
            .and_then(|time| DateTime::from_timestamp(time, 0))
            .filter(|time| *time <= fetched_at + chrono::Duration::minutes(15));
        if snapshot.observed_at.is_some() {
            snapshot.current = Some(CurrentWeather {
                temperature_c: bounded(current.temperature_2m, -150.0, 100.0),
                apparent_temperature_c: bounded(current.apparent_temperature, -150.0, 100.0),
                wind_speed_mph: bounded(current.wind_speed_10m, 0.0, 400.0),
                wind_direction_deg: bounded(current.wind_direction_10m, 0.0, 360.0),
                weather_code: current.weather_code,
                is_day: is_day(current.is_day),
            });
        }
    }
    if let Some(hourly) = raw.hourly {
        let count = hourly.time.len();
        if count > 192
            || !hourly.time.windows(2).all(|times| times[0] < times[1])
            || [
                hourly.temperature_2m.len(),
                hourly.weather_code.len(),
                hourly.is_day.len(),
            ]
            .iter()
            .any(|length| *length != 0 && *length != count)
        {
            return Err("Weather response contained misaligned forecast periods.".into());
        }
        check_unit(&raw.hourly_units, "time", "unixtime", count > 0)?;
        check_unit(
            &raw.hourly_units,
            "temperature_2m",
            "°C",
            hourly.temperature_2m.iter().any(Option::is_some),
        )?;
        for (i, timestamp) in hourly.time.iter().enumerate() {
            let at = DateTime::from_timestamp(*timestamp, 0)
                .ok_or("Weather response contained an invalid forecast time.")?;
            snapshot.hourly.push(HourlyWeather {
                at,
                temperature_c: bounded(
                    hourly.temperature_2m.get(i).copied().flatten(),
                    -150.0,
                    100.0,
                ),
                weather_code: hourly.weather_code.get(i).copied().flatten(),
                is_day: is_day(hourly.is_day.get(i).copied().flatten()),
            });
        }
    }
    if snapshot.current.is_none() && snapshot.hourly.is_empty() {
        return Err("Weather response had no usable observations or forecast.".into());
    }
    Ok(snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_after_supports_seconds_http_dates_and_rounds_delays_up() {
        let now: DateTime<Utc> = "2026-10-12T12:00:00.500Z".parse().unwrap();
        assert_eq!(retry_after("120", now), Some(120));
        assert_eq!(retry_after(" 0 ", now), Some(0));
        assert_eq!(retry_after("Mon, 12 Oct 2026 12:00:01 GMT", now), Some(1));
        assert_eq!(retry_after("Mon, 12 Oct 2026 12:02:01 GMT", now), Some(121));
        assert_eq!(retry_after("Mon, 12 Oct 2026 11:00:00 GMT", now), Some(0));
        assert_eq!(retry_after("691200", now), Some(8 * 24 * 60 * 60));
        assert_eq!(
            retry_after("999999999999999999999999999999", now),
            Some(u64::MAX)
        );
        for invalid in [
            "",
            "-5",
            "1.5",
            "+120",
            "later",
            "https://example.invalid/private",
        ] {
            assert_eq!(retry_after(invalid, now), None);
        }
    }

    #[test]
    fn status_errors_preserve_retry_delay_without_echoing_remote_text_or_urls() {
        let mut headers = HeaderMap::new();
        headers.insert(RETRY_AFTER, "300".parse().unwrap());
        headers.insert(
            "location",
            "https://example.invalid/private?key=never-log-this"
                .parse()
                .unwrap(),
        );
        for status in [
            StatusCode::TOO_MANY_REQUESTS,
            StatusCode::SERVICE_UNAVAILABLE,
        ] {
            let error = status_error(status, &headers, Utc::now());
            assert_eq!(error.retry_after_seconds, Some(300));
            assert!(error.message.contains(&status.as_u16().to_string()));
            assert!(!error.to_string().contains("example.invalid"));
            assert!(!error.to_string().contains("never-log-this"));
        }
        headers.insert(
            RETRY_AFTER,
            "https://example.invalid/private".parse().unwrap(),
        );
        let error = status_error(StatusCode::TOO_MANY_REQUESTS, &headers, Utc::now());
        assert_eq!(error.retry_after_seconds, None);
        assert!(!error.to_string().contains("example.invalid"));
        let local: ProviderError = "Local validation error".into();
        assert_eq!(local.to_string(), "Local validation error");
        assert_eq!(local.retry_after_seconds, None);
    }

    #[test]
    fn zip_is_exact_country_filtered_and_preserves_leading_zeroes() {
        let bytes = br#"{"results":[
            {"country_code":"CA","postcodes":["02108"],"latitude":45,"longitude":-70,"timezone":"America/Toronto"},
            {"country_code":"US","postcodes":["02108-1234"],"latitude":42,"longitude":-71,"timezone":"America/New_York"},
            {"country_code":"US","postcodes":["02108"],"latitude":42.36,"longitude":-71.06,"timezone":"America/New_York"}
        ]}"#;
        let location = parse_location(bytes, "02108").unwrap();
        assert_eq!(location.postal_code, "02108");
        assert_eq!(location.latitude, 42.36);
        assert_eq!(location.elevation, 0.0);
        assert!(parse_location(bytes, "01755").is_err());
        assert!(parse_location(bytes, "2108").is_err());
    }

    #[test]
    fn missing_or_invalid_location_fields_never_become_zero_coordinates() {
        for fields in [
            "",
            ",\"latitude\":91,\"longitude\":0,\"timezone\":\"UTC\"",
            ",\"latitude\":42,\"longitude\":-71,\"timezone\":\"made/up\"",
        ] {
            let json = format!(
                "{{\"results\":[{{\"country_code\":\"US\",\"postcodes\":[\"02108\"]{fields}}}]}}"
            );
            assert!(parse_location(json.as_bytes(), "02108").is_err());
        }
    }

    fn weather_fixture() -> serde_json::Value {
        serde_json::json!({
            "current_units": {"time":"unixtime", "temperature_2m":"°C", "apparent_temperature":"°C", "wind_speed_10m":"mp/h", "wind_direction_10m":"°"},
            "current": {"time":1720000000, "temperature_2m":21.5, "apparent_temperature":null, "wind_speed_10m":9.4, "wind_direction_10m":270, "weather_code":2, "is_day":1},
            "hourly_units": {"time":"unixtime", "temperature_2m":"°C"},
            "hourly": {"time":[1720000800,1720004400], "temperature_2m":[22,null], "weather_code":[2,63], "is_day":[1,0]}
        })
    }

    #[test]
    fn weather_keeps_observation_time_null_fields_and_utc_forecast_instants() {
        let now = DateTime::from_timestamp(1720000100, 0).unwrap();
        let weather = parse_weather(&serde_json::to_vec(&weather_fixture()).unwrap(), now).unwrap();
        assert_eq!(weather.fetched_at, now);
        assert_eq!(weather.observed_at.unwrap().timestamp(), 1720000000);
        assert_eq!(weather.current.unwrap().apparent_temperature_c, None);
        assert_eq!(weather.hourly[1].temperature_c, None);
        assert_eq!(weather.hourly[1].is_day, Some(false));
    }

    #[test]
    fn bad_units_and_misaligned_forecast_fail_without_silently_corrupting_numbers() {
        let mut json = weather_fixture();
        json["current_units"]["temperature_2m"] = "°F".into();
        assert!(parse_weather(&serde_json::to_vec(&json).unwrap(), Utc::now()).is_err());
        let mut json = weather_fixture();
        json["hourly"]["temperature_2m"] = serde_json::json!([22]);
        assert!(parse_weather(&serde_json::to_vec(&json).unwrap(), Utc::now()).is_err());
    }

    #[tokio::test]
    #[ignore = "live provider smoke test; requires network"]
    async fn live_zip_and_weather() {
        let client = Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap();
        let location = resolve_zip(&client, "02108").await.unwrap();
        assert_eq!(location.timezone, "America/New_York");
        let weather = fetch_weather(&client, &location).await.unwrap();
        assert!(weather.current.is_some());
        assert!(weather.hourly.len() >= 3);
    }
}
