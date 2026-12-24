/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.416154
+ Revised: 	2026/12/24 13:47:20.374482
*/

//! Double progression: reps climb to the top of the range, then the load goes up and the reps start again. With the
//! body alone there is no load to add, so the reps go on climbing (`body.rs`).

use crate::{Feel, Kit, Rules, SetRecord};
use serde::{Deserialize, Serialize};

/// The load a deload leaves, in percent.
pub(crate) const DELOAD_PERCENT: u32 = 90;
/// The most sets spent finding a first load.
pub(crate) const FINDING_SETS: usize = 6;

/// How an exercise is trained.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scheme {
    /// What it is loaded with.
    pub kit: Kit,
    /// Working sets in a session.
    pub sets: usize,
    /// The fewest and the most reps of its range.
    pub reps: (u32, u32),
    /// The rest between sets, in seconds.
    pub rest_s: u32,
    /// How it climbs, adapts and backs off.
    #[serde(default, skip_serializing_if = "Rules::usual")]
    pub rules: Rules,
}

/// What to lift next, and how near the exercise is to having adapted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    /// The load, in grams.
    pub load_g: u32,
    /// The reps of every set.
    pub reps: u32,
    /// Whether the load is still being found, set by set.
    pub finding: bool,
    /// Sessions in a row that fell under the range.
    pub fails: u32,
    /// Times the top of the range was reached since the last failure or adaptation.
    pub tops: u32,
    /// Whether the load was brought down and has not climbed since: such a session never counts as a decline.
    pub eased: bool,
}

impl Target {
    /// The target of a lifter who knows the weight they usually lift: that load, from the bottom of the range.
    #[must_use]
    pub fn known(scheme: &Scheme, load_g: u32) -> Self {
        Self {
            load_g: scheme.round(load_g),
            finding: false,
            ..Self::unknown(scheme)
        }
    }

    /// The first target of a lifter nothing is known about: light, and climbing set by set.
    #[must_use]
    pub const fn unknown(scheme: &Scheme) -> Self {
        Self {
            load_g: scheme.kit.starting_g(),
            reps: scheme.reps.0,
            finding: true,
            fails: 0,
            tops: 0,
            eased: false,
        }
    }

    /// The first target in another rep range: the load the same strength lifts for that range's fewest reps. With the body
    /// alone, or while the load is still being found, only the reps move.
    #[must_use]
    pub fn moved_to(&self, scheme: &Scheme) -> Self {
        if self.finding || scheme.kit == Kit::Body {
            return Self {
                reps: self.reps.clamp(scheme.reps.0, scheme.reps.1),
                ..*self
            };
        }
        let load_g = u64::from(self.load_g) * u64::from(30 + self.reps) / u64::from(30 + scheme.reps.0);
        Self {
            eased: self.eased,
            ..Self::known(scheme, u32::try_from(load_g).unwrap_or(self.load_g))
        }
    }

    /// Whether the exercise has met its adaptation rule.
    #[must_use]
    pub const fn adapted(&self, scheme: &Scheme) -> bool {
        self.tops >= scheme.rules.tops
    }

    /// The next set of this session, given the sets already done: its load and reps, or `None` when it is over.
    #[must_use]
    pub fn next_set(&self, scheme: &Scheme, done: &[SetRecord]) -> Option<(u32, u32)> {
        let Some(last) = done.last() else {
            return Some((self.load_g, self.reps));
        };
        if scheme.kit == Kit::Body {
            return self.next_body_set(scheme, done, last);
        }
        if self.finding {
            return self.next_finding_set(scheme, done, last);
        }
        if done.len() >= scheme.sets {
            return None;
        }
        Some(match (last.met(), last.feel) {
            (true, Feel::Nothing) => (scheme.scale(last.load_g, 105), last.target),
            (true, _) => (last.load_g, last.target),
            (false, _) if last.reps < scheme.reps.0 => (scheme.scale(last.load_g, 95), scheme.reps.0),
            (false, _) => (last.load_g, last.reps),
        })
    }

    /// Finding the load: heavier while it feels light; the search ends at "hard", at a missed rep, or after six sets.
    fn next_finding_set(&self, scheme: &Scheme, done: &[SetRecord], last: &SetRecord) -> Option<(u32, u32)> {
        let percent = match last.feel {
            Feel::Nothing => 125,
            Feel::Easy => 112,
            Feel::Solid => 105,
            Feel::Hard | Feel::Limit => 100,
        };
        let found = !last.met() || percent == 100;
        if done.len() >= FINDING_SETS || (found && done.len() >= scheme.sets) {
            return None;
        }
        let percent = if last.met() { percent } else { 90 };
        Some((scheme.scale(last.load_g, percent), self.reps))
    }

    /// The target of the next session, from this one's sets.
    #[must_use]
    pub fn after(&self, scheme: &Scheme, sets: &[SetRecord]) -> Self {
        let Some(last) = sets.last() else {
            return *self;
        };
        if scheme.kit == Kit::Body {
            return self.after_body(scheme, sets);
        }
        if self.finding {
            return self.found(scheme, sets, last);
        }
        let all_met = sets.len() >= scheme.sets && sets.iter().all(|s| s.reps >= self.reps && s.load_g >= self.load_g);
        let failed = sets.iter().any(|s| s.reps < scheme.reps.0);
        let maximal = sets.iter().any(|s| s.feel == Feel::Limit);
        match (failed, all_met && !maximal) {
            (true, _) => self.failed(scheme),
            (false, true) => self.climbed(scheme, sets),
            (false, false) => Self { fails: 0, ..*self },
        }
    }

    /// The target of the next session after one trained on a rough day: what was won is kept, what was lost is not.
    #[must_use]
    pub fn after_rough(&self, scheme: &Scheme, sets: &[SetRecord]) -> Self {
        let next = self.after(scheme, sets);
        let lighter = next.load_g < self.load_g || (scheme.kit == Kit::Body && next.reps < self.reps);
        if !self.finding && (next.fails > self.fails || lighter) {
            *self
        } else {
            next
        }
    }

    fn found(&self, scheme: &Scheme, sets: &[SetRecord], last: &SetRecord) -> Self {
        let heaviest = sets.iter().filter(|s| s.met()).map(|s| s.load_g).max();
        let settled = !last.met() || last.feel >= Feel::Hard;
        Self {
            load_g: heaviest.unwrap_or(scheme.scale(last.load_g, 90)),
            finding: !settled,
            ..*self
        }
    }

    fn failed(&self, scheme: &Scheme) -> Self {
        let fails = self.fails + 1;
        if fails < scheme.rules.fails {
            return Self {
                fails,
                tops: 0,
                ..*self
            };
        }
        let load_g = scheme.scale(self.load_g, DELOAD_PERCENT);
        Self {
            load_g,
            reps: scheme.reps.0,
            fails: 0,
            tops: 0,
            eased: true,
            ..*self
        }
    }

    fn climbed(&self, scheme: &Scheme, sets: &[SetRecord]) -> Self {
        let easy = sets.iter().all(|s| s.feel <= Feel::Easy);
        if self.reps < scheme.reps.1 {
            let reps = (self.reps + if easy { 2 } else { 1 }).min(scheme.reps.1);
            return Self {
                reps,
                fails: 0,
                ..*self
            };
        }
        let load_g = scheme.scale(self.load_g, 102);
        Self {
            load_g,
            reps: scheme.reps.0,
            fails: 0,
            tops: self.tops + 1,
            eased: false,
            ..*self
        }
    }
}
