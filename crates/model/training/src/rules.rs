/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:59:42.687592
+ Revised: 	2026/12/23 14:59:42.687592
*/

//! The numbers behind an exercise's progress that Pro mode can change. A plan the app made leaves them all as they
//! are, and a log only holds the ones that were changed.

use serde::{Deserialize, Serialize};

/// How an exercise climbs, adapts and backs off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    /// The smallest change of load, in grams; `None` for its kit's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_g: Option<u32>,
    /// Times the top of the range must be reached, with no failure between, for the exercise to have adapted.
    pub tops: u32,
    /// Failed sessions in a row that bring the load down.
    pub fails: u32,
}

impl Rules {
    /// The app's own rules.
    pub const USUAL: Self = Self {
        step_g: None,
        tops: 2,
        fails: 2,
    };

    /// Whether nothing was changed.
    #[must_use]
    pub fn usual(&self) -> bool {
        *self == Self::USUAL
    }
}

impl Default for Rules {
    fn default() -> Self {
        Self::USUAL
    }
}
