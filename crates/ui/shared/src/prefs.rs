/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.518394
+ Revised: 	2026/12/24 12:39:40.242599
*/

//! The settings, kept on the device as JSON. An unknown or missing one falls back to its default.

use kartres_i18n::Lang;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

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
    /// The double helix.
    Dna,
}

impl MascotChoice {
    /// The mascots everyone has, as Settings lists them.
    pub const FREE: [Self; 2] = [Self::Wheel, Self::Triskele];
    /// The subscription's, as Settings lists them.
    pub const PAID: [Self; 9] = [
        Self::Stag,
        Self::Serpent,
        Self::Spiral,
        Self::Oak,
        Self::Labyrinth,
        Self::Torc,
        Self::Rosette,
        Self::Tetraskele,
        Self::Dna,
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
            Self::Dna => "dna",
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
    /// The settings a newer version wrote that this one can't read. They are written back as they came, so an older
    /// device doesn't undo a newer one's choice.
    #[serde(skip)]
    unread: Map<String, Value>,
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
            unread: Map::new(),
        }
    }
}

impl Prefs {
    /// The settings in `text`. One that can't be read, such as a mascot only a newer version has, takes its default
    /// and leaves the others as they are.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let given: Map<String, Value> = serde_json::from_str(text).unwrap_or_else(|err| {
            tracing::warn!(%err, "the settings could not be read; using the defaults");
            Map::new()
        });
        let ours = Self::default().fields();
        let (mut read, mut unread) = (Map::new(), Map::new());
        for (name, value) in given {
            let alone = Value::Object(Map::from_iter([(name.clone(), value.clone())]));
            if ours.contains_key(&name) && Self::deserialize(&alone).is_ok() {
                read.insert(name, value);
            } else {
                tracing::warn!(name, "a setting could not be read; using its default");
                unread.insert(name, value);
            }
        }
        Self {
            unread,
            ..Self::deserialize(&Value::Object(read)).unwrap_or_default()
        }
    }

    /// The settings as they are kept and shared, with the ones this version can't read as they came.
    #[must_use]
    pub fn document(&self) -> Value {
        let mut fields = self.fields();
        fields.extend(self.unread.clone());
        Value::Object(fields)
    }

    /// Changes them. A setting the person gives a new value is theirs again, whatever a newer version wrote in it.
    pub(crate) fn change(&mut self, change: impl FnOnce(&mut Self)) {
        let before = self.fields();
        change(self);
        let after = self.fields();
        self.unread.retain(|name, _| before.get(name) == after.get(name));
    }

    fn fields(&self) -> Map<String, Value> {
        match serde_json::to_value(self) {
            Ok(Value::Object(fields)) => fields,
            _ => Map::new(),
        }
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
            ..Prefs::default()
        };
        assert_eq!(Prefs::parse(&prefs.document().to_string()), prefs);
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
    fn a_choice_from_a_newer_version_leaves_the_other_settings_alone() {
        let mut prefs = Prefs::parse("{\"lang\":\"gl\",\"mascot\":\"a_newer_one\",\"sound\":false,\"new\":1}");
        assert_eq!((prefs.lang.as_deref(), prefs.sound), (Some("gl"), false));
        assert_eq!(prefs.mascot, MascotChoice::default());

        prefs.change(|p| p.theme = Theme::Day);
        let kept = prefs.document();
        assert_eq!((&kept["mascot"], &kept["new"]), (&"a_newer_one".into(), &1.into()));

        prefs.change(|p| p.mascot = MascotChoice::Triskele);
        let kept = prefs.document();
        assert_eq!((&kept["mascot"], &kept["new"]), (&"triskele".into(), &1.into()));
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
