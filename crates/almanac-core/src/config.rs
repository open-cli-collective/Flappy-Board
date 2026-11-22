use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct ChannelConfig {
    pub id: String,
    pub enabled: bool,
    pub dwell_ms: u64,
}
impl Default for ChannelConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            enabled: true,
            dwell_ms: 45_000,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Transition {
    pub r#type: String,
    pub direction: String,
    pub duration_ms: u64,
    pub sweep_ms: u64,
    pub max_flips: u8,
    pub glyph_cycle: String,
}
impl Default for Transition {
    fn default() -> Self {
        Self {
            r#type: "wave".into(),
            direction: "left-to-right".into(),
            duration_ms: 1200,
            sweep_ms: 400,
            max_flips: 6,
            glyph_cycle: " ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,!?-:/".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct DisplayConfig {
    pub columns: usize,
    pub rows: usize,
    pub aspect_ratio: f64,
    pub character_scale: f64,
    pub face_color: String,
    pub text_color: String,
    pub frame_color: Option<String>,
    pub font_family: String,
    pub reduced_motion: serde_json::Value,
    pub transition: Transition,
}
impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            // Dimensions are required from configuration; zero means not configured.
            columns: 0,
            rows: 0,
            aspect_ratio: 0.525,
            character_scale: 1.,
            face_color: "#2a2f37".into(),
            text_color: "#f0f0e9".into(),
            frame_color: None,
            font_family: "\"Helvetica Neue\",Arial,sans-serif".into(),
            reduced_motion: serde_json::json!("system"),
            transition: Transition::default(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct LocationConfig {
    pub postal_code: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct InterruptConfig {
    pub aircraft: bool,
    pub space: bool,
    pub policy: crate::scheduler::Policy,
}
impl Default for InterruptConfig {
    fn default() -> Self {
        Self {
            aircraft: true,
            space: true,
            policy: crate::scheduler::Policy::default(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct ProviderPolicies {
    pub location: crate::polling::Policy,
    pub weather: crate::polling::Policy,
    pub alerts: crate::polling::Policy,
    pub earthquakes: crate::polling::Policy,
    pub aircraft: crate::polling::Policy,
    pub routes: crate::polling::Policy,
}
impl Default for ProviderPolicies {
    fn default() -> Self {
        Self {
            location: crate::polling::Policy {
                interval_seconds: 1800,
                max_requests_per_day: 4,
            },
            weather: crate::polling::Policy {
                interval_seconds: 1800,
                max_requests_per_day: 48,
            },
            alerts: crate::polling::Policy {
                interval_seconds: 600,
                max_requests_per_day: 144,
            },
            earthquakes: crate::polling::Policy {
                interval_seconds: 900,
                max_requests_per_day: 96,
            },
            aircraft: crate::polling::Policy {
                interval_seconds: 60,
                max_requests_per_day: 1440,
            },
            routes: crate::polling::Policy {
                interval_seconds: 21600,
                max_requests_per_day: 12,
            },
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Config {
    pub location: LocationConfig,
    pub display: DisplayConfig,
    pub channels: Vec<ChannelConfig>,
    pub database: PathBuf,
    pub content_pack: Option<PathBuf>,
    pub demo: bool,
    pub interrupts: InterruptConfig,
    pub providers: ProviderPolicies,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            location: LocationConfig::default(),
            display: DisplayConfig::default(),
            channels: crate::registry::CHANNELS
                .iter()
                .filter(|channel| channel.interrupt_kind().is_none())
                .map(|channel| ChannelConfig {
                    id: channel.id.into(),
                    enabled: channel.enabled_by_default(),
                    ..Default::default()
                })
                .collect(),
            database: "almanac.sqlite3".into(),
            content_pack: None,
            demo: false,
            interrupts: InterruptConfig::default(),
            providers: ProviderPolicies::default(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path)
            .map_err(|e| format!("Cannot read config {}: {e}", path.display()))?;
        let mut config: Self =
            serde_json::from_slice(&bytes).map_err(|e| format!("Invalid config: {e}"))?;
        config.validate()?;
        let directory = path.parent().unwrap_or_else(|| Path::new("."));
        if config.database.is_relative() {
            config.database = directory.join(&config.database);
        }
        if let Some(pack) = &mut config.content_pack {
            if pack.is_relative() {
                *pack = directory.join(&*pack);
            }
        }
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), String> {
        self.providers.location.validate(900)?;
        self.providers.weather.validate(900)?;
        self.providers.alerts.validate(300)?;
        self.providers.earthquakes.validate(900)?;
        self.providers.aircraft.validate(30)?;
        self.providers.routes.validate(900)?;
        let policy = &self.interrupts.policy;
        if policy.combined_limit > 60
            || policy.aircraft_limit > policy.combined_limit
            || !(0..=86_400_000).contains(&policy.aircraft_cooldown_ms)
            || !(0..=3_600_000).contains(&policy.recovery_ms)
            || !(3_600_000..=604_800_000).contains(&policy.aircraft_dedup_ms)
            || !(3000..=30_000).contains(&policy.transition_timeout_ms)
        {
            return Err("Invalid interrupt limits or timing policy".into());
        }
        let zip = &self.location.postal_code;
        if !zip.is_empty() && (zip.len() != 5 || !zip.bytes().all(|b| b.is_ascii_digit())) {
            return Err("location.postalCode must be a five-digit US ZIP string".into());
        }
        let d = &self.display;
        if d.columns == 0 || d.rows == 0 {
            return Err(
                "Set display.rows and display.columns explicitly; Flappy Board has no default grid"
                    .into(),
            );
        }
        if !(22..=64).contains(&d.columns)
            || !(6..=16).contains(&d.rows)
            || d.columns * d.rows > 1024
        {
            return Err(
                "Almanac cards require 22–64 columns and 6–16 rows (at most 1024 cells)".into(),
            );
        }
        if !(0.25..=2.).contains(&d.aspect_ratio) || !(0.25..=2.).contains(&d.character_scale) {
            return Err("Display aspectRatio and characterScale must be between 0.25 and 2".into());
        }
        let color = |s: &str| {
            s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
        };
        if !color(&d.face_color)
            || !color(&d.text_color)
            || d.frame_color.as_deref().is_some_and(|c| !color(c))
        {
            return Err("Display colors must be #RRGGBB".into());
        }
        if d.font_family.trim().is_empty()
            || !(d.reduced_motion.is_boolean() || d.reduced_motion == "system")
        {
            return Err("Invalid fontFamily or reducedMotion".into());
        }
        let t = &d.transition;
        if !["instant", "flip", "wave"].contains(&t.r#type.as_str())
            || ![
                "left-to-right",
                "right-to-left",
                "top-to-bottom",
                "bottom-to-top",
            ]
            .contains(&t.direction.as_str())
        {
            return Err("Invalid transition type or direction".into());
        }
        if t.duration_ms > 2000
            || (t.r#type != "instant" && t.duration_ms == 0)
            || (t.r#type == "wave" && t.sweep_ms >= t.duration_ms)
            || !(1..=10).contains(&t.max_flips)
        {
            return Err("Transitions must finish within 2000ms; maxFlips must be 1–10; wave sweep must be shorter than duration".into());
        }
        let cycle: Vec<&str> = t.glyph_cycle.graphemes(true).collect();
        if !(2..=256).contains(&cycle.len())
            || cycle.iter().collect::<HashSet<_>>().len() != cycle.len()
            || t.glyph_cycle.contains(['\t', '\r', '\n'])
        {
            return Err(
                "glyphCycle must contain 2–256 distinct graphemes without line breaks".into(),
            );
        }
        let mut ids = HashSet::new();
        for channel in &self.channels {
            if crate::registry::find(&channel.id)
                .is_none_or(|definition| definition.interrupt_kind().is_some())
                || !ids.insert(&channel.id)
            {
                return Err(format!("Unknown or duplicate channel: {}", channel.id));
            }
            if !(1000..=86_400_000).contains(&channel.dwell_ms) {
                return Err("Channel dwellMs must be between 1000 and 86400000".into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_requires_explicit_dimensions_and_accepts_supported_boards() {
        let mut config = Config::default();
        assert_eq!((config.display.rows, config.display.columns), (0, 0));
        assert!(config.validate().unwrap_err().contains("no default grid"));
        for (rows, columns, valid) in [
            (6, 22, true),
            (8, 56, true),
            (16, 64, true),
            (5, 22, false),
            (6, 21, false),
            (17, 64, false),
            (16, 65, false),
        ] {
            config.display.rows = rows;
            config.display.columns = columns;
            assert_eq!(config.validate().is_ok(), valid, "{rows}x{columns}");
        }
    }
    #[test]
    fn loading_config_rejects_missing_or_partial_grid_dimensions() {
        let path = std::env::temp_dir().join(format!(
            "almanac-config-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        for source in [
            r#"{}"#,
            r#"{"display":{}}"#,
            r#"{"display":{"rows":6}}"#,
            r#"{"display":{"columns":22}}"#,
        ] {
            std::fs::write(&path, source).unwrap();
            assert!(Config::load(&path)
                .unwrap_err()
                .contains("Set display.rows and display.columns explicitly"));
        }
        std::fs::write(&path, r#"{"display":{"rows":6,"columns":22}}"#).unwrap();
        assert!(Config::load(&path).is_ok());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn strict_config_preserves_zip_and_rejects_zero_loops() {
        let mut c: Config = serde_json::from_str(
            r#"{"location":{"postalCode":"02108"},"display":{"rows":6,"columns":22}}"#,
        )
        .unwrap();
        assert_eq!(c.location.postal_code, "02108");
        assert!(c.validate().is_ok());
        c.channels[0].dwell_ms = 0;
        assert!(c.validate().is_err());
        assert!(serde_json::from_str::<Config>(r#"{"location":{"postalCode":2108}}"#).is_err());
        assert!(serde_json::from_str::<Config>(r#"{"typo":true}"#).is_err());
    }
    #[test]
    fn older_configs_receive_feed_defaults_and_each_cadence_is_validated() {
        let mut config: Config = serde_json::from_str(r#"{"display":{"rows":6,"columns":22},"providers":{"weather":{"intervalSeconds":1800,"maxRequestsPerDay":48}}}"#).unwrap();
        assert_eq!(config.providers.alerts.interval_seconds, 600);
        assert_eq!(config.providers.earthquakes.max_requests_per_day, 96);
        assert!(config
            .channels
            .iter()
            .filter(|channel| ["nws_alerts", "earthquakes"].contains(&channel.id.as_str()))
            .all(|channel| channel.enabled));
        assert!(config.validate().is_ok());
        config.providers.alerts.interval_seconds = 299;
        assert!(config.validate().is_err());
        config.providers.alerts.interval_seconds = 300;
        config.providers.earthquakes.interval_seconds = 899;
        assert!(config.validate().is_err());
        config.providers.earthquakes.interval_seconds = 900;
        assert!(config.validate().is_ok());
    }
    #[test]
    fn museum_objects_start_off_and_other_working_channels_start_on() {
        let config = Config::default();
        let enabled = |id: &str| config.channels.iter().find(|c| c.id == id).unwrap().enabled;
        assert!(!enabled("met_object"));
        assert!(enabled("word_of_day"));
        assert!(enabled("science_history"));
    }
    #[test]
    fn animation_contract_is_bounded() {
        let mut c = Config::default();
        c.display.rows = 6;
        c.display.columns = 22;
        c.display.transition.max_flips = 11;
        assert!(c.validate().is_err());
        c.display.transition.max_flips = 6;
        c.display.transition.glyph_cycle = "👩‍💻👩‍💻".into();
        assert!(c.validate().is_err());
        c.display.transition.glyph_cycle = " A👩‍💻".into();
        assert!(c.validate().is_ok());
    }
}
