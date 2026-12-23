/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:42.259511
+ Revised: 	2026/12/23 15:30:52.132691
*/

//! Progress with the body alone: the load never changes, so the reps carry all of it.
//!
//! The first session finds how many reps are hard, going up set by set. After that the reps climb by one or two a
//! session, past the top of the range too. Every three reps won count as once at the top, which is the pace of a load
//! climbing through eight, nine and ten.

use crate::progress::{DELOAD_PERCENT, FINDING_SETS};
use crate::{Feel, Scheme, SetRecord, Target};

/// The most reps ever asked for.
const MOST_REPS: u32 = 50;
/// The reps won that count as reaching the top of a range once.
const REPS_A_TOP: u32 = 3;

impl Target {
    /// The next set of this session, or `None` when it is over.
    pub(crate) fn next_body_set(&self, scheme: &Scheme, done: &[SetRecord], last: &SetRecord) -> Option<(u32, u32)> {
        let more = match (last.met(), last.feel) {
            (true, Feel::Nothing) => 5,
            (true, Feel::Easy) => 3,
            (true, Feel::Solid) => 1,
            _ => 0,
        };
        let searching = self.finding && more > 0;
        let sets = if searching { FINDING_SETS } else { scheme.sets };
        if done.len() >= sets {
            return None;
        }
        let reps = if last.met() { last.target } else { last.reps.max(1) };
        let more = if searching || last.feel == Feel::Nothing {
            more
        } else {
            0
        };
        Some((0, (reps + more).min(MOST_REPS)))
    }

    /// The target of the next session, from this one's sets.
    pub(crate) fn after_body(&self, scheme: &Scheme, sets: &[SetRecord]) -> Self {
        let Some(last) = sets.last() else {
            return *self;
        };
        if self.finding {
            let most = sets.iter().map(|s| s.reps).max().unwrap_or(1).clamp(1, MOST_REPS);
            let settled = !last.met() || last.feel >= Feel::Hard;
            return Self {
                reps: most,
                finding: !settled,
                ..*self
            };
        }
        // someone who starts under the range is held to their own target, not to its bottom
        let floor = scheme.reps.0.min(self.reps);
        if sets.iter().any(|s| s.reps < floor) {
            return self.failed_body(scheme);
        }
        let all_met = sets.len() >= scheme.sets && sets.iter().all(|s| s.reps >= self.reps);
        if !all_met || sets.iter().any(|s| s.feel == Feel::Limit) {
            return Self { fails: 0, ..*self };
        }
        let easy = sets.iter().all(|s| s.feel <= Feel::Easy);
        let reps = (self.reps + if easy { 2 } else { 1 }).min(MOST_REPS);
        // at the most there is nothing left to win, and every session done counts
        let top = reps / REPS_A_TOP > self.reps / REPS_A_TOP || self.reps == MOST_REPS;
        Self {
            reps,
            fails: 0,
            tops: self.tops + u32::from(top),
            eased: self.eased && !top,
            ..*self
        }
    }

    fn failed_body(&self, scheme: &Scheme) -> Self {
        let fails = self.fails + 1;
        let deload = fails >= scheme.rules.fails;
        Self {
            reps: if deload {
                self.reps_at(DELOAD_PERCENT)
            } else {
                self.reps
            },
            fails: if deload { 0 } else { fails },
            tops: 0,
            eased: deload || self.eased,
            ..*self
        }
    }

    /// The reps at `percent` of this target's, at least one fewer when there is one to take.
    pub(crate) fn reps_at(&self, percent: u32) -> u32 {
        (self.reps * percent / 100).min(self.reps.saturating_sub(1)).max(1)
    }
}
