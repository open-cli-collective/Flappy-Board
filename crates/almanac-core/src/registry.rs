use crate::{
    content::{Channel, DateMath, HomeWeather},
    model::InterruptKind,
};
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Feed {
    Location,
    Weather,
    Alerts,
    Earthquakes,
    Aircraft,
    Routes,
}

pub struct FeedDefinition {
    pub id: Feed,
    pub name: &'static str,
    pub url: &'static str,
    pub attribution: &'static str,
}

pub const FEEDS: &[FeedDefinition] = &[
    FeedDefinition { id: Feed::Location, name: "Location", url: "https://open-meteo.com/en/docs/geocoding-api", attribution: "Geocoding by Open-Meteo / GeoNames; cached after resolution" },
    FeedDefinition { id: Feed::Weather, name: "Open-Meteo", url: "https://open-meteo.com/", attribution: "Weather data by Open-Meteo" },
    FeedDefinition { id: Feed::Alerts, name: "NWS alerts", url: "https://www.weather.gov/documentation/services-web-api", attribution: "National Weather Service active alerts for the configured home area" },
    FeedDefinition { id: Feed::Earthquakes, name: "USGS earthquakes", url: "https://earthquake.usgs.gov/earthquakes/feed/v1.0/geojson.php", attribution: "USGS seven-day earthquake feed; nearby smaller events and major worldwide earthquakes" },
    FeedDefinition { id: Feed::Aircraft, name: "ADSB.lol", url: "https://www.adsb.lol/", attribution: "Aircraft data under ODbL; polling requires aircraft enabled" },
    FeedDefinition { id: Feed::Routes, name: "VRS listed routes", url: crate::route::ROUTE_SOURCE, attribution: "CC0 standing data; local lookup; 3 requests reserved per refresh; routes older than 7 days omitted" },
];

pub enum Adapter {
    Generated(&'static dyn Channel),
    Curated,
    Aircraft,
    SpaceTest,
    Planned,
}

pub struct ChannelDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub source: &'static str,
    pub feeds: &'static [Feed],
    pub adapter: Adapter,
    pub test_action: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub toggle: bool,
    pub test_action: Option<&'static str>,
    pub history: bool,
}

impl ChannelDefinition {
    pub fn interrupt_kind(&self) -> Option<InterruptKind> {
        match self.adapter {
            Adapter::Aircraft => Some(InterruptKind::Aircraft),
            Adapter::SpaceTest => Some(InterruptKind::Space),
            _ => None,
        }
    }

    pub fn implemented(&self) -> bool {
        !matches!(self.adapter, Adapter::Planned | Adapter::SpaceTest)
    }

    pub fn enabled_by_default(&self) -> bool {
        self.implemented() && !OFF_BY_DEFAULT.contains(&self.id)
    }

    pub fn capabilities(&self) -> Capabilities {
        Capabilities {
            toggle: self.implemented(),
            test_action: self.test_action,
            history: matches!(self.adapter, Adapter::Aircraft),
        }
    }
}

// Working channels that start switched off. Museum objects are visual by nature
// and read as catalog text on the board.
const OFF_BY_DEFAULT: &[&str] = &["met_object"];

// Register a channel here once; configuration, composition, and controls share this inventory.
pub static CHANNELS: &[ChannelDefinition] = &[
    ChannelDefinition {
        id: "home_weather",
        name: "Home weather",
        source: "Open-Meteo",
        feeds: &[Feed::Location, Feed::Weather],
        adapter: Adapter::Generated(&HomeWeather),
        test_action: None,
    },
    ChannelDefinition {
        id: "nws_alerts",
        name: "Weather alerts",
        source: "National Weather Service",
        feeds: &[Feed::Location, Feed::Alerts],
        adapter: Adapter::Generated(&crate::alerts::WeatherAlerts),
        test_action: None,
    },
    ChannelDefinition {
        id: "city_weather",
        name: "City weather",
        source: "Weather feeds",
        feeds: &[],
        adapter: Adapter::Planned,
        test_action: None,
    },
    ChannelDefinition {
        id: "daylight_ledger",
        name: "Daylight ledger",
        source: "Local calculations",
        feeds: &[],
        adapter: Adapter::Planned,
        test_action: None,
    },
    ChannelDefinition {
        id: "daylight_twin_shadow",
        name: "Daylight twin & shadow",
        source: "Local calculations",
        feeds: &[],
        adapter: Adapter::Planned,
        test_action: None,
    },
    ChannelDefinition {
        id: "earthquakes",
        name: "Earthquakes",
        source: "USGS",
        feeds: &[Feed::Location, Feed::Earthquakes],
        adapter: Adapter::Generated(&crate::earthquakes::Earthquakes),
        test_action: None,
    },
    ChannelDefinition {
        id: "natural_events",
        name: "Natural events",
        source: "NASA EONET",
        feeds: &[],
        adapter: Adapter::Planned,
        test_action: None,
    },
    ChannelDefinition {
        id: "planetary_vitals",
        name: "Planetary vitals",
        source: "Earth observation feeds",
        feeds: &[],
        adapter: Adapter::Planned,
        test_action: None,
    },
    ChannelDefinition {
        id: "science_history",
        name: "Science history",
        source: "Local content pack",
        feeds: &[Feed::Location],
        adapter: Adapter::Curated,
        test_action: None,
    },
    ChannelDefinition {
        id: "century_history",
        name: "A century ago",
        source: "Local content pack",
        feeds: &[Feed::Location],
        adapter: Adapter::Curated,
        test_action: None,
    },
    ChannelDefinition {
        id: "met_object",
        name: "Museum object",
        source: "Local content pack",
        feeds: &[Feed::Location],
        adapter: Adapter::Curated,
        test_action: None,
    },
    ChannelDefinition {
        id: "word_of_day",
        name: "Word of the day",
        source: "Local content pack",
        feeds: &[Feed::Location],
        adapter: Adapter::Curated,
        test_action: None,
    },
    ChannelDefinition {
        id: "date_math",
        name: "Today's number",
        source: "Local calculations",
        feeds: &[Feed::Location],
        adapter: Adapter::Generated(&DateMath),
        test_action: None,
    },
    ChannelDefinition {
        id: "solar_darkness",
        name: "Sun & darkness",
        source: "Local calculations",
        feeds: &[],
        adapter: Adapter::Planned,
        test_action: None,
    },
    ChannelDefinition {
        id: "motion_celestial",
        name: "Celestial motion",
        source: "Astronomy calculations",
        feeds: &[],
        adapter: Adapter::Planned,
        test_action: None,
    },
    ChannelDefinition {
        id: "aircraft",
        name: "Aircraft",
        source: "ADSB.lol + local VRS route cache",
        feeds: &[Feed::Location, Feed::Aircraft, Feed::Routes],
        adapter: Adapter::Aircraft,
        test_action: Some("test_aircraft"),
    },
    ChannelDefinition {
        id: "space",
        name: "Space passes",
        source: "Sample cards only",
        feeds: &[],
        adapter: Adapter::SpaceTest,
        test_action: Some("test_space"),
    },
];

pub fn find(id: &str) -> Option<&'static ChannelDefinition> {
    CHANNELS.iter().find(|channel| channel.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn registrations_have_unique_ids_valid_dependencies_and_matching_adapters() {
        let mut ids = HashSet::new();
        let mut actions = HashSet::new();
        for channel in CHANNELS {
            assert!(ids.insert(channel.id));
            assert!(!channel.name.is_empty() && !channel.source.is_empty());
            assert!(channel
                .feeds
                .iter()
                .all(|id| FEEDS.iter().any(|feed| feed.id == *id)));
            if let Adapter::Generated(adapter) = channel.adapter {
                assert_eq!(channel.id, adapter.id());
            }
            if let Some(action) = channel.test_action {
                assert!(actions.insert(action));
                assert!(channel.interrupt_kind().is_some());
            }
        }
    }
}
