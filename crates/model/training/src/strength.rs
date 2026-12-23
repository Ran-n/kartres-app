/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.643116
+ Revised: 	2026/12/23 13:14:38.714291
*/

//! Estimated strength: one figure per exercise and session, from the sets done.

use crate::SetRecord;

/// Sets longer than this say little about strength, so they only count when there is nothing better.
const RELIABLE_REPS: u32 = 10;
/// What the body alone counts as. Results are only compared with others of the same exercise, so any fixed figure
/// gives the same changes; it is not the person's weight.
const BODY_G: u32 = 60_000;

/// The one-rep maximum this set suggests, in grams: Epley, with the reps left in reserve counted as done.
#[must_use]
pub fn estimate_g(set: &SetRecord) -> u32 {
    if set.reps == 0 {
        return 0;
    }
    let reps_tenths = u64::from(set.reps * 10 + set.feel.reserve_tenths());
    let load_g = if set.load_g == 0 { BODY_G } else { set.load_g };
    let grams = u64::from(load_g) * (300 + reps_tenths) / 300;
    u32::try_from(grams).unwrap_or(u32::MAX)
}

/// The session's figure for one exercise: its best set of ten reps or fewer, else its best set. With the body
/// alone the reps are all there is to go by, so every set counts. `None` without a rep.
#[must_use]
pub fn session_estimate_g(sets: &[SetRecord]) -> Option<u32> {
    let best = |limit: u32| {
        sets.iter()
            .filter(|s| s.reps > 0 && (s.reps <= limit || s.load_g == 0))
            .map(estimate_g)
            .max()
    };
    best(RELIABLE_REPS).or_else(|| best(u32::MAX))
}

/// The change from `from` to `to` in basis points (100 = 1%).
#[must_use]
pub fn change_bp(from: u32, to: u32) -> i64 {
    if from == 0 {
        return 0;
    }
    (i64::from(to) - i64::from(from)) * 10_000 / i64::from(from)
}
