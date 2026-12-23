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

/// The mascots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MascotChoice {
    /// The eight-spoke wheel.
    #[default]
    Wheel,
    /// The Celtic triskele.
    Triskele,
    /// The antlered skull.
    Stag,
    /// The serpent that eats its tail.
    Serpent,
    /// The castro spiral.
    Spiral,
    /// The oak, the Celtic tree of life.
    Oak,
    /// The labyrinth of Mogor.
    Labyrinth,
    /// The torc.
    Torc,
    /// The six-petal rosette.
    Rosette,
    /// The four-armed spiral.
    Tetraskele,
}

impl MascotChoice {
    /// The mascots everyone has, as Settings lists them.
    pub const FREE: [Self; 2] = [Self::Wheel, Self::Triskele];
    /// The subscription's, as Settings lists them.
    pub const PAID: [Self; 8] = [
        Self::Stag,
        Self::Serpent,
        Self::Spiral,
        Self::Oak,
        Self::Labyrinth,
        Self::Torc,
        Self::Rosette,
        Self::Tetraskele,
    ];

    /// Its name in the mascot's own code.
    #[must_use]
    pub const fn voice(self) -> &'static str {
        match self {
            Self::Wheel => "wheel",
            Self::Triskele => "tri",
            Self::Stag => "stag",
            Self::Serpent => "snake",
            Self::Spiral => "spiral",
            Self::Oak => "oak",
            Self::Labyrinth => "maze",
            Self::Torc => "torc",
            Self::Rosette => "rose",
            Self::Tetraskele => "tetra",
        }
    }
}

/// The mascot's colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[expect(missing_docs, reason = "the names say it all")]
pub enum Accent {
    #[default]
    Blood,
    Ember,
    Gold,
    Jade,
    Ice,
    Violet,
    Rose,
}

impl Accent {
    /// Every colour, as Settings lists them.
    pub const ALL: [Self; 7] = [
        Self::Blood,
        Self::Ember,
        Self::Gold,
        Self::Jade,
        Self::Ice,
        Self::Violet,
        Self::Rose,
    ];

    /// The colour itself.
    #[must_use]
    pub const fn hex(self) -> &'static str {
        match self {
            Self::Blood => "#e0443c",
            Self::Ember => "#ff7a1a",
            Self::Gold => "#e0b12e",
            Self::Jade => "#2fbf8a",
            Self::Ice => "#4fb6e0",
            Self::Violet => "#9b6cff",
            Self::Rose => "#ff4f9a",
        }
    }
}

/// Where the mascot shows the level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LevelShown {
    /// On a plaque under it.
    #[default]
    Plaque,
    /// Inside the figure.
    Inside,
    /// As tally marks.
    Tally,
    /// As Ogham strokes.
    Ogham,
}

impl LevelShown {
    /// Every way, as Settings lists them.
    pub const ALL: [Self; 4] = [Self::Plaque, Self::Inside, Self::Tally, Self::Ogham];

    /// Its name in the mascot's own code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Plaque => "plaque",
            Self::Inside => "inside",
            Self::Tally => "tally",
            Self::Ogham => "ogham",
        }
    }
}

/// How the mascot looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Looks {
    /// Which one it is.
    pub mascot: MascotChoice,
    /// Its colour.
    pub accent: Accent,
    /// Where it shows the level.
    pub level: LevelShown,
    /// Whether the level is in Roman numerals.
    pub roman: bool,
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
    /// The mascot's colour.
    pub accent: Accent,
    /// Where the mascot shows the level.
    pub level: LevelShown,
    /// Whether the level is in Roman numerals.
    pub roman: bool,
    /// Whether sets and sessions sound and vibrate.
    pub sound: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            lang: None,
            theme: Theme::default(),
            mascot: MascotChoice::default(),
            accent: Accent::default(),
            level: LevelShown::default(),
            roman: false,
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

    /// How the person wants the mascot to look.
    #[must_use]
    pub const fn looks(&self) -> Looks {
        Looks {
            mascot: self.mascot,
            accent: self.accent,
            level: self.level,
            roman: self.roman,
        }
    }

    /// The same without what only the subscription opens. The choice stays, and waits for one.
    #[must_use]
    pub fn free_looks(&self) -> Looks {
        let free = MascotChoice::FREE.contains(&self.mascot);
        Looks {
            mascot: if free { self.mascot } else { MascotChoice::default() },
            ..Looks::default()
        }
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
            accent: Accent::Jade,
            level: LevelShown::Ogham,
            roman: true,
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

    #[test]
    fn the_looks_go_back_to_the_free_ones_without_a_subscription() {
        let prefs = Prefs {
            mascot: MascotChoice::Oak,
            accent: Accent::Ice,
            roman: true,
            ..Prefs::default()
        };
        assert_eq!(prefs.looks().mascot, MascotChoice::Oak);
        assert_eq!(prefs.free_looks(), Looks::default());
        let free = Prefs {
            mascot: MascotChoice::Triskele,
            ..Prefs::default()
        };
        assert_eq!(free.free_looks().mascot, MascotChoice::Triskele);
    }
}
