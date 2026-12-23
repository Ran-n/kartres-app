/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.564812
+ Revised: 	2026/12/23 07:49:40.564812
*/

//! One finished set, and how big a reward it earns.

use crate::Feel;
use serde::{Deserialize, Serialize};

/// A set as it was done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetRecord {
    /// The load, in grams (0 for the body alone).
    pub load_g: u32,
    /// The reps managed.
    pub reps: u32,
    /// The reps asked for.
    pub target: u32,
    /// How it felt.
    pub feel: Feel,
    /// How long the set took, in seconds.
    pub work_s: u32,
    /// How long the rest before it lasted, in seconds (0 for the first).
    pub rest_s: u32,
}

/// The three tiers of a set's reward. None of them punishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetReward {
    /// Fewer reps than asked for: a soft, warm sound.
    Soft,
    /// All done: the normal hit.
    Full,
    /// Beyond the target, or the target without feeling it: the big one.
    Beyond,
}

impl SetRecord {
    /// Whether every rep asked for was done.
    #[must_use]
    pub const fn met(&self) -> bool {
        self.reps >= self.target
    }

    /// The reward this set earns.
    #[must_use]
    pub const fn reward(&self) -> SetReward {
        if !self.met() {
            SetReward::Soft
        } else if self.reps > self.target || matches!(self.feel, Feel::Nothing) {
            SetReward::Beyond
        } else {
            SetReward::Full
        }
    }
}
