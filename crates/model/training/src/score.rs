/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.487454
+ Revised: 	2026/12/24 12:39:15.744753
*/

//! Scoring: whether an exercise, and then the session, progressed, held or declined.
//!
//! An exercise is compared with its **mark**, the last level it was credited for, not with the session before. Slow
//! gains therefore add up until they pass the noise, instead of hiding under it for ever.

use crate::strength::change_bp;
use serde::{Deserialize, Serialize};

/// The noise a new lifter is given: 5%.
const DEFAULT_NOISE_BP: i64 = 500;
/// The learned noise stays between 3% and 10%.
const NOISE_RANGE_BP: (i64, i64) = (300, 1_000);
/// Sessions of an exercise before its own noise is trusted.
const LEARN_AFTER: usize = 6;
/// How many estimates are kept to learn from.
const KEEP: usize = 12;

/// How one exercise, or a whole session, went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// Beyond the noise, upwards.
    Progressed,
    /// Within the noise, or a single bad day.
    Held,
    /// Below the noise twice in a row.
    Declined,
}

/// Whether a session may count as a decline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strictness {
    /// It may.
    Full,
    /// It may not: a rough day, or a load brought down on purpose. It neither warns nor teaches the usual variation.
    Lenient,
}

/// What an exercise is measured against.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    /// The estimate last credited, in grams; 0 before the first session.
    pub credited_g: u32,
    /// The latest estimates, oldest first.
    pub recent_g: Vec<u32>,
    /// Whether the last session was already below the noise.
    pub warned: bool,
}

impl Mark {
    /// How far an estimate must move to count, in basis points: 5% at first, then the lifter's own usual change from
    /// one session to the next.
    #[must_use]
    pub fn noise_bp(&self) -> i64 {
        if self.recent_g.len() < LEARN_AFTER {
            return DEFAULT_NOISE_BP;
        }
        let changes: Vec<i64> = self.recent_g.windows(2).map(|w| change_bp(w[0], w[1]).abs()).collect();
        let mean = changes.iter().sum::<i64>() / i64::try_from(changes.len()).unwrap_or(1).max(1);
        mean.clamp(NOISE_RANGE_BP.0, NOISE_RANGE_BP.1)
    }

    /// Starts again from the estimate of a first session back, trained as asked with a load the time away brought down:
    /// the mark from before would count the lighter load itself as a decline. Answers whether it had to.
    pub fn come_back(&mut self, estimate_g: u32) -> bool {
        let is_below = self.credited_g > 0 && change_bp(self.credited_g, estimate_g) <= -self.noise_bp();
        if is_below {
            *self = Self {
                credited_g: estimate_g,
                recent_g: vec![estimate_g],
                warned: false,
            };
        }
        is_below
    }

    /// Scores a session's estimate and moves the mark when it is credited. The first estimate of all sets the mark
    /// and counts as progress.
    pub fn score(&mut self, estimate_g: u32, strictness: Strictness) -> Outcome {
        let change = change_bp(self.credited_g, estimate_g);
        let noise = self.noise_bp();
        let below = change <= -noise;
        if below && strictness == Strictness::Lenient {
            return Outcome::Held;
        }
        let outcome = if self.credited_g == 0 || change >= noise {
            Outcome::Progressed
        } else if below && self.warned {
            Outcome::Declined
        } else {
            Outcome::Held
        };
        self.warned = below && outcome == Outcome::Held;
        if outcome != Outcome::Held {
            self.credited_g = estimate_g;
        }
        self.recent_g.push(estimate_g);
        if self.recent_g.len() > KEEP {
            self.recent_g.remove(0);
        }
        outcome
    }
}

/// The session's outcome from its exercises': more up than down, more down than up, or neither.
#[must_use]
pub fn session_outcome(exercises: &[Outcome]) -> Outcome {
    let count = |o: Outcome| exercises.iter().filter(|&&e| e == o).count();
    match count(Outcome::Progressed).cmp(&count(Outcome::Declined)) {
        std::cmp::Ordering::Greater => Outcome::Progressed,
        std::cmp::Ordering::Less => Outcome::Declined,
        std::cmp::Ordering::Equal => Outcome::Held,
    }
}
