/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.163846
+ Revised: 	2026/12/23 07:49:40.163846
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
    /// progressed can fill the cycle. The next cycle is expected to take as long as the one just filled.
    #[must_use]
    pub fn advance(self, outcome: Outcome, adapted: Adapted) -> (Self, Move) {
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
