/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:38.814414
+ Revised: 	2026/12/23 07:49:38.814414
*/

//! The launch languages.

use crate::{Strings, locales};

/// A language the app speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    /// Galician.
    Gl,
    /// English.
    En,
    /// Spanish.
    Es,
    /// Portuguese.
    Pt,
    /// French.
    Fr,
    /// German.
    De,
    /// Esperanto.
    Eo,
}

impl Lang {
    /// Every language, in the order Settings lists them.
    pub const ALL: [Self; 7] = [Self::Gl, Self::En, Self::Es, Self::Pt, Self::Fr, Self::De, Self::Eo];

    /// Its two-letter code, as saved and as the page's `lang`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Gl => "gl",
            Self::En => "en",
            Self::Es => "es",
            Self::Pt => "pt",
            Self::Fr => "fr",
            Self::De => "de",
            Self::Eo => "eo",
        }
    }

    /// Its own name for itself.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Gl => "Galego",
            Self::En => "English",
            Self::Es => "Español",
            Self::Pt => "Português",
            Self::Fr => "Français",
            Self::De => "Deutsch",
            Self::Eo => "Esperanto",
        }
    }

    /// The language of a system locale such as `gl-ES` or `pt_BR`; `None` for one the app doesn't speak.
    #[must_use]
    pub fn from_locale(locale: &str) -> Option<Self> {
        let code = locale.split(['-', '_']).next()?.to_ascii_lowercase();
        Self::ALL.into_iter().find(|lang| lang.code() == code)
    }

    /// Its texts.
    #[must_use]
    pub const fn strings(self) -> &'static Strings {
        match self {
            Self::Gl => &locales::gl::STRINGS,
            Self::En => &locales::en::STRINGS,
            Self::Es => &locales::es::STRINGS,
            Self::Pt => &locales::pt::STRINGS,
            Self::Fr => &locales::fr::STRINGS,
            Self::De => &locales::de::STRINGS,
            Self::Eo => &locales::eo::STRINGS,
        }
    }

    /// The mark between whole and tenths.
    #[must_use]
    pub const fn decimal_mark(self) -> char {
        if matches!(self, Self::En) { '.' } else { ',' }
    }
}
