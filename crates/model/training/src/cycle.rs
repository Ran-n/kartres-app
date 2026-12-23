/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.163846
+ Revised: 	2026/12/23 15:30:52.839409
*/

//! The cycle the mascot shows: steps won and lost, and the level a full one gives.
//!
//! The length is a forecast. The results decide when the cycle fills: an early adaptation shortens it, a late one
//! stretches it.

use crate::Outcome;
use serde::{Deserialize, Serialize};

/// Where the mascot stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cycle {
    /// The level, from 1.
    pub level: u32,
    /// Steps won in this cycle.
    pub step: u32,
    /// The steps the cycle is expected to take, at least 1.
    pub length: u32,
}

/// What the mascot does at the end of a session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Move {
    /// One step forward.
    Charged,
    /// The cycle filled: a new level.
    Adapted,
    /// It stays where it stands.
    Held,
    /// One step back.
    Slipped,
    /// One step back past the start of the cycle: a level is lost.
    Regressed,
}

impl Cycle {
    /// The first cycle.
    #[must_use]
    pub const fn first(length: u32) -> Self {
        Self {
            level: 1,
            step: 0,
            length: if length == 0 { 1 } else { length },
        }
    }

    /// Moves on by a session's outcome; `adapted` says the main exercises have met their rule. Only a session that
    /// progressed can fill the cycle. The next cycle is expected to take as long as the one just filled. At the start of a
    /// cycle there is no step to lose: a decline then holds, unless what earned the level is itself lost.
    #[must_use]
    pub fn advance(self, outcome: Outcome, adapted: Adapted, ground: Ground) -> (Self, Move) {
        match (outcome, adapted) {
            (Outcome::Progressed, Adapted::Yes) => (
                Self {
                    level: self.level + 1,
                    step: 0,
                    length: self.step + 1,
                },
                Move::Adapted,
            ),
            (Outcome::Progressed, Adapted::NotYet) => {
                let step = self.step + 1;
                (
                    Self {
                        step,
                        length: self.length.max(step + 1),
                        ..self
                    },
                    Move::Charged,
                )
            }
            (Outcome::Declined, _) if self.step > 0 => (
                Self {
                    step: self.step - 1,
                    ..self
                },
                Move::Slipped,
            ),
            (Outcome::Declined, _) if self.level > 1 && ground == Ground::Lost => (
                Self {
                    level: self.level - 1,
                    step: self.length - 1,
                    ..self
                },
                Move::Regressed,
            ),
            _ => (self, Move::Held),
        }
    }
}

/// Whether the cycle's main exercises have adapted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adapted {
    /// At least one has still to.
    NotYet,
    /// All of them have.
    Yes,
}

/// Whether the lifter still has what earned the level they stand on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    /// They do.
    Kept,
    /// A main exercise fell back under what earned it.
    Lost,
}
