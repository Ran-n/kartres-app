/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 11:51:09.116387
+ Revised: 	2026/12/27 11:51:09.116387
*/

//! Whether to look for a new version now, and how. Nothing here asks anybody: `run` does.

use kartres_updater::{Checked, hurried_wait, next_check_at};

/// How much a check is wanted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wish {
    /// The person switched the checks off.
    Off,
    /// As usual, but for a version passed over.
    Usual,
    /// Whatever was chosen: Settings can't be reached, or a newer version wrote part of the log, which only an update
    /// can show.
    Always,
}

/// A check that is due.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Due {
    /// At once, for the version that wrote the newer records.
    Hurried,
    /// For any newer version.
    Any,
    /// For any but the one passed over.
    Unskipped,
}

/// What decides it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct State {
    pub started_at: i64,
    /// This run's last check. One of an earlier run puts nothing off: every start checks.
    pub last: Option<Checked>,
    pub wish: Wish,
    /// The failed checks for a newer version's records, while none was answered.
    pub hurried: Option<u32>,
    /// Whether the last answer was a version the person passed over.
    pub is_passed_over: bool,
}

impl State {
    pub fn due(self, now: i64) -> Option<Due> {
        if self.hurried.is_some_and(|missed| now >= self.after_a_miss(missed, now)) {
            return Some(Due::Hurried);
        }
        let is_time = now >= next_check_at(self.started_at, self.last, now);
        match self.wish {
            Wish::Always if is_time || self.is_passed_over => Some(Due::Any),
            Wish::Usual if is_time => Some(Due::Unskipped),
            _ => None,
        }
    }

    fn after_a_miss(self, missed: u32, now: i64) -> i64 {
        match self.last {
            Some(Checked::Unsettled(at)) => at.min(now).saturating_add(hurried_wait(missed)),
            _ => now,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_000_000_000;
    const START: State = State {
        started_at: NOW,
        last: None,
        wish: Wish::Usual,
        hurried: None,
        is_passed_over: false,
    };

    #[test]
    fn a_start_checks_unless_it_was_switched_off() {
        assert_eq!(START.due(NOW), None, "the first screen comes first");
        assert_eq!(START.due(NOW + 2), Some(Due::Unskipped));
        let off = State {
            wish: Wish::Off,
            ..START
        };
        assert_eq!(off.due(NOW + 9999), None);
    }

    #[test]
    fn without_a_way_to_settings_nothing_is_passed_over() {
        let shut = State {
            wish: Wish::Always,
            ..START
        };
        assert_eq!(shut.due(NOW + 2), Some(Due::Any));
        let last = Some(Checked::Answered(NOW));
        assert_eq!(State { last, ..shut }.due(NOW + 5), None);
        let passed = State {
            last,
            is_passed_over: true,
            ..shut
        };
        assert_eq!(passed.due(NOW + 5), Some(Due::Any));
        assert_eq!(
            State {
                wish: Wish::Usual,
                ..passed
            }
            .due(NOW + 5),
            None
        );
    }

    #[test]
    fn newer_records_check_at_once_and_soon_after_each_failure() {
        let met = State {
            wish: Wish::Always,
            hurried: Some(0),
            last: Some(Checked::Answered(NOW)),
            ..START
        };
        assert_eq!(met.due(NOW), Some(Due::Hurried));
        let missed = State {
            hurried: Some(2),
            last: Some(Checked::Unsettled(NOW)),
            ..met
        };
        assert_eq!(missed.due(NOW + 119), None);
        assert_eq!(missed.due(NOW + 120), Some(Due::Hurried));
    }

    #[test]
    fn newer_records_go_on_asking_once_answered() {
        let met = State {
            wish: Wish::Always,
            last: Some(Checked::Unsettled(NOW)),
            ..START
        };
        assert_eq!(met.due(NOW + 899), None);
        assert_eq!(met.due(NOW + 900), Some(Due::Any), "a release still going up");
        let answered = State {
            last: Some(Checked::Answered(NOW)),
            ..met
        };
        assert_eq!(
            answered.due(NOW + 3600),
            Some(Due::Any),
            "the offer isn't lost to a version passed over"
        );
    }
}
