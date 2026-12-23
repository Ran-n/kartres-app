/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.722380
+ Revised: 	2026/12/23 13:14:38.821352
*/

//! What time away does to the next session. It is applied when the app opens, to the session already kept ready.

use crate::{Kit, Scheme, Target};

/// Days away up to which nothing changes: three weeks.
const NO_CHANGE_DAYS: u32 = 21;
/// Days away up to which the load drops to 90%: eight weeks.
const SHORT_DAYS: u32 = 56;
/// Days away up to which the load drops to 80%: sixteen weeks. Beyond it, the load is found again.
const LONG_DAYS: u32 = 112;

/// The load to come back to, in percent; `None` when it must be found again from light.
#[must_use]
pub const fn comeback_percent(days_away: u32) -> Option<u32> {
    if days_away <= NO_CHANGE_DAYS {
        Some(100)
    } else if days_away <= SHORT_DAYS {
        Some(90)
    } else if days_away <= LONG_DAYS {
        Some(80)
    } else {
        None
    }
}

/// `target` as it should be after `days_away` days.
#[must_use]
pub fn after_time_off(target: &Target, scheme: &Scheme, days_away: u32) -> Target {
    match comeback_percent(days_away) {
        Some(100) => *target,
        Some(percent) if scheme.kit == Kit::Body => Target {
            reps: target.reps_at(percent),
            ..*target
        },
        Some(percent) => Target {
            load_g: scheme.kit.scale(target.load_g, percent),
            reps: scheme.reps.0,
            ..*target
        },
        None => Target::unknown(scheme),
    }
}
