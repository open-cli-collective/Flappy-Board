use crate::model::{Card, Message};
use crate::providers::{Location, WeatherSnapshot};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use chrono_tz::Tz;

pub struct Context<'a> {
    pub now: DateTime<Utc>,
    pub location: Option<&'a Location>,
    pub weather: Option<&'a WeatherSnapshot>,
    pub alerts: Option<&'a crate::alerts::AlertsSnapshot>,
    pub earthquakes: Option<&'a crate::earthquakes::EarthquakeSnapshot>,
}

impl Context<'_> {
    pub fn local_date(&self) -> Option<NaiveDate> {
        Some(
            self.now
                .with_timezone(&self.location?.timezone.parse::<Tz>().ok()?)
                .date_naive(),
        )
    }
}

pub trait Channel: Sync {
    fn id(&self) -> &'static str;
    fn compose(&self, context: &Context<'_>) -> Option<Card>;
    fn candidates(&self, context: &Context<'_>) -> Vec<Card> {
        self.compose(context).into_iter().collect()
    }
    fn repeat_after_ms(&self) -> Option<i64> {
        None
    }
}

pub struct HomeWeather;
pub struct DateMath;

fn card(channel_id: &str, item_id: String, lines: Vec<String>, valid_on: Option<String>) -> Card {
    Card {
        channel_id: channel_id.into(),
        parts: vec![Message {
            cells: vec![],
            id: format!("{item_id}:0"),
            lines,
        }],
        item_id,
        dwell_ms: 45_000,
        valid_on,
        valid_until_ms: None,
    }
}

fn temperature(celsius: f64) -> String {
    format!(
        "{:.0}F/{:.0}C",
        (celsius * 1.8 + 32.0).round() + 0.0,
        celsius.round() + 0.0
    )
}

fn compass(degrees: f64) -> &'static str {
    ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][((degrees / 45.0).round() as usize) % 8]
}

// Text keeps every condition legible before the renderer's icon assets are audited.
pub fn weather_condition(code: Option<u16>, is_day: Option<bool>) -> &'static str {
    match code {
        Some(0) if is_day == Some(false) => "CLEAR NIGHT",
        Some(0) => "CLEAR",
        Some(1) if is_day == Some(false) => "MOSTLY CLEAR NIGHT",
        Some(1) => "MAINLY CLEAR",
        Some(2) if is_day == Some(false) => "PARTLY CLOUDY NIGHT",
        Some(2) => "PARTLY CLOUDY",
        Some(3) => "OVERCAST",
        Some(45) => "FOG",
        Some(48) => "RIME FOG",
        Some(51) => "LIGHT DRIZZLE",
        Some(53) => "DRIZZLE",
        Some(55) => "DENSE DRIZZLE",
        Some(56) => "LIGHT FREEZING DRIZZLE",
        Some(57) => "DENSE FREEZING DRIZZLE",
        Some(61) => "LIGHT RAIN",
        Some(63) => "RAIN",
        Some(65) => "HEAVY RAIN",
        Some(66) => "LIGHT FREEZING RAIN",
        Some(67) => "HEAVY FREEZING RAIN",
        Some(71) => "LIGHT SNOW",
        Some(73) => "SNOW",
        Some(75) => "HEAVY SNOW",
        Some(77) => "SNOW GRAINS",
        Some(80) => "LIGHT RAIN SHOWERS",
        Some(81) => "RAIN SHOWERS",
        Some(82) => "HEAVY RAIN SHOWERS",
        Some(85) => "LIGHT SNOW SHOWERS",
        Some(86) => "HEAVY SNOW SHOWERS",
        Some(95) => "THUNDERSTORM",
        Some(96) => "THUNDERSTORM WITH HAIL",
        Some(97) => "HEAVY THUNDERSTORM",
        Some(99) => "THUNDERSTORM WITH HEAVY HAIL",
        _ => "CONDITIONS VARY",
    }
}

impl Channel for HomeWeather {
    fn id(&self) -> &'static str {
        "home_weather"
    }

    fn compose(&self, context: &Context<'_>) -> Option<Card> {
        let weather = context.weather?;
        let zone = context.location?.timezone.parse::<Tz>().ok()?;
        let mut lines = vec!["HOME WEATHER".into()];
        let current = weather.current.as_ref().filter(|_| {
            weather.observed_at.is_some_and(|at| {
                context.now.signed_duration_since(at) <= chrono::Duration::hours(6)
                    && at <= context.now + chrono::Duration::minutes(15)
            })
        });
        if let Some(current) = current {
            if let Some(celsius) = current.temperature_c {
                lines.push(format!(
                    "{}  {}",
                    temperature(celsius),
                    weather_condition(current.weather_code, current.is_day)
                ));
            } else if current.weather_code.is_some() {
                lines.push(weather_condition(current.weather_code, current.is_day).into());
            }
            if let Some(celsius) = current.apparent_temperature_c {
                lines.push(format!("FEELS LIKE {}", temperature(celsius)));
            }
            if let Some(speed) = current.wind_speed_mph {
                lines.push(match current.wind_direction_deg {
                    Some(direction) => {
                        format!("WIND FROM {}  {:.0} MPH", compass(direction), speed)
                    }
                    None => format!("WIND {:.0} MPH", speed),
                });
            }
        }
        let forecast: Vec<_> = weather
            .hourly
            .iter()
            .filter(|hour| hour.at > context.now)
            .take(3)
            .filter(|hour| hour.temperature_c.is_some() || hour.weather_code.is_some())
            .collect();
        if !forecast.is_empty() {
            lines.push(String::new());
            for hour in forecast {
                let degrees = hour.temperature_c.map(temperature).unwrap_or_default();
                lines.push(format!(
                    "{}  {}  {}",
                    hour.at.with_timezone(&zone).format("%H:%M"),
                    degrees,
                    weather_condition(hour.weather_code, hour.is_day)
                ));
            }
        }
        if lines.len() == 1 {
            return None;
        }
        // shortcut: sunrise, sunset, Moon and precipitation need the local astronomy/interval slice.
        Some(card(
            self.id(),
            format!("weather:{}", weather.fetched_at.timestamp()),
            lines,
            None,
        ))
    }
}

impl Channel for DateMath {
    fn id(&self) -> &'static str {
        "date_math"
    }

    fn compose(&self, context: &Context<'_>) -> Option<Card> {
        let date = context.local_date()?;
        let (label, explanation) = date_fact(date)?;
        Some(card(
            self.id(),
            format!("math:{date}"),
            vec![
                "TODAY'S NUMBER".into(),
                String::new(),
                label,
                String::new(),
                explanation,
            ],
            Some(date.to_string()),
        ))
    }
}

fn is_prime(n: u32) -> bool {
    n >= 2
        && !(2..)
            .take_while(|divisor| divisor * divisor <= n)
            .any(|divisor| n.is_multiple_of(divisor))
}

fn date_fact(date: NaiveDate) -> Option<(String, String)> {
    let candidates = [
        (
            date.ordinal(),
            format!("DAY {} OF THE YEAR", date.ordinal()),
        ),
        (
            date.month() * 100 + date.day(),
            format!("THE DATE AS MMDD - {:02}{:02}", date.month(), date.day()),
        ),
    ];
    for (number, label) in &candidates {
        for base in 2u32..=40 {
            if base.pow(3) == *number {
                return Some((
                    label.clone(),
                    format!("{number} = {base}³ - A PERFECT CUBE"),
                ));
            }
            if base.pow(2) == *number {
                return Some((
                    label.clone(),
                    format!("{number} = {base}² - A PERFECT SQUARE"),
                ));
            }
            if base * (base + 1) / 2 == *number {
                return Some((label.clone(), format!("{number} = 1 + 2 + … + {base}")));
            }
        }
    }
    for (number, label) in candidates {
        let digits = number.to_string();
        if number >= 100 && digits.chars().eq(digits.chars().rev()) {
            return Some((label, format!("{number} READS THE SAME FORWARD & BACKWARD")));
        }
        if is_prime(number) {
            return Some((
                label,
                format!("{number} IS PRIME - DIVISIBLE ONLY BY 1 & ITSELF"),
            ));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::{CurrentWeather, HourlyWeather};
    use unicode_segmentation::UnicodeSegmentation;

    fn location() -> Location {
        Location {
            postal_code: "02108".into(),
            latitude: 42.36,
            longitude: -71.06,
            timezone: "America/New_York".into(),
            elevation: 0.0,
        }
    }

    #[test]
    fn date_selection_uses_home_date_across_midnight_and_leap_day() {
        let location = location();
        let now = "2024-03-01T01:00:00Z".parse().unwrap();
        let context = Context {
            alerts: None,
            earthquakes: None,
            now,
            location: Some(&location),
            weather: None,
        };
        assert_eq!(context.local_date().unwrap().to_string(), "2024-02-29");
        assert!(Context {
            now,
            alerts: None,
            earthquakes: None,
            location: None,
            weather: None
        }
        .local_date()
        .is_none());
        assert_eq!(
            date_fact(NaiveDate::from_ymd_opt(2026, 1, 25).unwrap())
                .unwrap()
                .1,
            "25 = 5² - A PERFECT SQUARE"
        );
        assert!(is_prime(283));
        assert!(!is_prime(1));
        assert!(!is_prime(285));
    }

    #[test]
    fn computed_cards_fit_and_are_deterministic_for_a_complete_leap_year() {
        let location = location();
        let start = "2024-01-01T17:00:00Z".parse::<DateTime<Utc>>().unwrap();
        for day in 0..366 {
            let context = Context {
                alerts: None,
                earthquakes: None,
                now: start + chrono::Duration::days(day),
                location: Some(&location),
                weather: None,
            };
            if let Some(card) = DateMath.compose(&context) {
                assert_eq!(card.dwell_ms, 45_000);
                assert_eq!(card.item_id, DateMath.compose(&context).unwrap().item_id);
                assert!(card.parts[0]
                    .lines
                    .iter()
                    .all(|line| line.graphemes(true).count() <= 56));
            }
        }
    }

    #[test]
    fn weather_omits_stale_current_and_keeps_future_forecast_without_exposing_location() {
        let location = location();
        let now = "2026-10-12T16:30:00Z".parse::<DateTime<Utc>>().unwrap();
        let weather = WeatherSnapshot {
            fetched_at: now - chrono::Duration::hours(7),
            observed_at: Some(now - chrono::Duration::hours(7)),
            current: Some(CurrentWeather {
                temperature_c: Some(10.0),
                apparent_temperature_c: None,
                wind_speed_mph: None,
                wind_direction_deg: None,
                weather_code: Some(0),
                is_day: Some(true),
            }),
            hourly: vec![HourlyWeather {
                at: now + chrono::Duration::minutes(30),
                temperature_c: Some(12.0),
                weather_code: Some(65),
                is_day: Some(true),
            }],
        };
        let context = Context {
            alerts: None,
            earthquakes: None,
            now,
            location: Some(&location),
            weather: Some(&weather),
        };
        let card = HomeWeather.compose(&context).unwrap();
        let text = card.parts[0].lines.join("\n");
        assert!(!text.contains("50F"));
        assert!(text.contains("13:00  54F/12C  HEAVY RAIN"));
        assert!(!text.contains("02108"));
        assert!(!text.contains("42.36"));
        assert!(!text.contains("NaN"));
    }

    #[test]
    fn condition_fallbacks_distinguish_intensity_freezing_and_night() {
        assert_ne!(
            weather_condition(Some(61), None),
            weather_condition(Some(65), None)
        );
        assert_ne!(
            weather_condition(Some(61), None),
            weather_condition(Some(66), None)
        );
        assert_eq!(weather_condition(Some(0), Some(false)), "CLEAR NIGHT");
        assert_eq!(weather_condition(Some(65535), None), "CONDITIONS VARY");
        for code in [
            0, 1, 2, 3, 45, 48, 51, 53, 55, 56, 57, 61, 63, 65, 66, 67, 71, 73, 75, 77, 80, 81, 82,
            85, 86, 95, 96, 97, 99, 65535,
        ] {
            assert!(
                format!(
                    "23:00  {}  {}",
                    temperature(-150.0),
                    weather_condition(Some(code), Some(false))
                )
                .graphemes(true)
                .count()
                    <= 56
            );
        }
        assert_eq!(temperature(-0.1), "32F/0C");
        assert_eq!(compass(360.0), "N");
    }
}
