/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.518394
+ Revised: 	2026/12/23 13:14:40.473649
*/

//! The settings, kept on the device as JSON. An unknown or missing one falls back to its default.

use kartres_i18n::Lang;
use serde::{Deserialize, Serialize};

/// Night, day, or whatever the system is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// As the system.
    #[default]
    System,
    /// Dark.
    Night,
    /// Light.
    Day,
}

impl Theme {
    /// Every theme, as Settings lists them.
    pub const ALL: [Self; 3] = [Self::System, Self::Night, Self::Day];

    /// Its class on the app's root.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Night => "night",
            Self::Day => "day",
        }
    }
}

/// The mascots everyone has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MascotChoice {
    /// The eight-spoke wheel.
    #[default]
    Wheel,
    /// The Celtic triskele.
    Triskele,
}

impl MascotChoice {
    /// Every free mascot, as Settings lists them.
    pub const ALL: [Self; 2] = [Self::Wheel, Self::Triskele];

    /// Its name in the mascot's own code.
    #[must_use]
    pub const fn voice(self) -> &'static str {
        match self {
            Self::Wheel => "wheel",
            Self::Triskele => "tri",
        }
    }
}

/// The settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// The language's code; `None` follows the system.
    pub lang: Option<String>,
    /// The theme.
    pub theme: Theme,
    /// The mascot.
    pub mascot: MascotChoice,
    /// Whether sets and sessions sound and vibrate.
    pub sound: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            lang: None,
            theme: Theme::default(),
            mascot: MascotChoice::default(),
            sound: true,
        }
    }
}

impl Prefs {
    /// The settings in `text`, or the defaults when it can't be read.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_else(|err| {
            tracing::warn!(%err, "the settings could not be read; using the defaults");
            Self::default()
        })
    }

    /// The language to show: the one chosen, else the system's, else English.
    #[must_use]
    pub fn language(&self) -> Lang {
        let system = || sys_locale::get_locale();
        self.lang
            .clone()
            .or_else(system)
            .and_then(|code| Lang::from_locale(&code))
            .unwrap_or(Lang::En)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_and_bad_ones_fall_back() {
        let prefs = Prefs {
            lang: Some("gl".into()),
            theme: Theme::Day,
            mascot: MascotChoice::Triskele,
            sound: false,
        };
        assert_eq!(Prefs::parse(&serde_json::to_string(&prefs).expect("json")), prefs);
        assert_eq!(
            Prefs::parse("{\"theme\":\"day\"}"),
            Prefs {
                theme: Theme::Day,
                ..Prefs::default()
            }
        );
        assert_eq!(Prefs::parse("nonsense"), Prefs::default());
    }

    #[test]
    fn the_chosen_language_wins() {
        assert_eq!(
            Prefs {
                lang: Some("eo".into()),
                ..Prefs::default()
            }
            .language(),
            Lang::Eo
        );
    }
}
