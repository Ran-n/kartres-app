/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.352670
+ Revised: 	2026/12/23 15:30:54.061048
*/

//! Loads in grams, and the steps a piece of kit can really make.

use crate::Scheme;
use serde::{Deserialize, Serialize};

/// What the exercise is loaded with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kit {
    /// A bar and plates.
    Barbell,
    /// A pair of dumbbells; the load is one of them.
    Dumbbell,
    /// A pin-loaded machine or cable.
    Machine,
    /// The body alone: its load is always 0, and only the reps change.
    Body,
}

impl Kit {
    /// The smallest change this kit allows, in grams.
    #[must_use]
    pub const fn step_g(self) -> u32 {
        match self {
            Self::Barbell | Self::Machine => 2_500,
            Self::Dumbbell => 2_000,
            Self::Body => 0,
        }
    }

    /// The first load to try, before anything is known: the empty bar, a light dumbbell, a light stack.
    #[must_use]
    pub const fn starting_g(self) -> u32 {
        match self {
            Self::Barbell => 20_000,
            Self::Dumbbell => 6_000,
            Self::Machine => 15_000,
            Self::Body => 0,
        }
    }
}

impl Scheme {
    /// The smallest change of its load, in grams: the one its rules ask for, else its kit's.
    #[must_use]
    pub fn step_g(&self) -> u32 {
        match (self.kit, self.rules.step_g) {
            (Kit::Body, _) => 0,
            (kit, step_g) => step_g.filter(|&g| g > 0).unwrap_or(kit.step_g()),
        }
    }

    /// `load_g` on the nearest step, never below one step.
    #[must_use]
    pub fn round(&self, load_g: u32) -> u32 {
        let step = self.step_g();
        if step == 0 {
            return 0;
        }
        (load_g.saturating_add(step / 2) / step).max(1) * step
    }

    /// `load_g` changed to `percent` of itself and rounded, moving at least one step in that direction when the
    /// percentage asks for a change.
    #[must_use]
    pub fn scale(&self, load_g: u32, percent: u32) -> u32 {
        let step = self.step_g();
        let scaled = self.round(u32::try_from(u64::from(load_g) * u64::from(percent) / 100).unwrap_or(u32::MAX - step));
        match percent.cmp(&100) {
            std::cmp::Ordering::Greater => scaled.max(self.round(load_g) + step),
            std::cmp::Ordering::Less => scaled.min(self.round(load_g).saturating_sub(step)).max(step),
            std::cmp::Ordering::Equal => scaled,
        }
    }
}
