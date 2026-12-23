/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.234478
+ Revised: 	2026/12/23 07:49:40.234478
*/

//! How a set felt: the five pictures the user taps, and the reps they leave in reserve.

use serde::{Deserialize, Serialize};

/// One tap on the five-step scale, easiest first, as the screen lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Feel {
    /// Felt nothing: five reps or more were left.
    Nothing,
    /// Easy: about four were left.
    Easy,
    /// Solid: about three were left.
    Solid,
    /// Hard: one or two were left.
    Hard,
    /// Almost couldn't: none were left.
    Limit,
}

impl Feel {
    /// Every step, in the order the screen shows them.
    pub const ALL: [Self; 5] = [Self::Nothing, Self::Easy, Self::Solid, Self::Hard, Self::Limit];

    /// The reps left in reserve, in tenths of a rep.
    #[must_use]
    pub const fn reserve_tenths(self) -> u32 {
        match self {
            Self::Nothing => 50,
            Self::Easy => 40,
            Self::Solid => 30,
            Self::Hard => 15,
            Self::Limit => 0,
        }
    }
}
