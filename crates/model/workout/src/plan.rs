/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.384125
+ Revised: 	2026/12/23 07:49:41.384125
*/

//! The starter plan: push, pull and legs, in turn. Each day opens with its main lift, whose results decide the cycle.

use kartres_training::{Kit, Scheme};
use serde::{Deserialize, Serialize};

/// The exercises of the starter plan. The names in the log are these, so they never change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Exercise {
    /// Barbell bench press.
    BenchPress,
    /// Dumbbell shoulder press.
    ShoulderPress,
    /// Cable triceps pushdown.
    TricepsPushdown,
    /// Barbell row.
    BarbellRow,
    /// Lat pulldown.
    LatPulldown,
    /// Dumbbell curl.
    DumbbellCurl,
    /// Back squat.
    Squat,
    /// Romanian deadlift.
    RomanianDeadlift,
    /// Machine calf raise.
    CalfRaise,
}

/// One training day of the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Day {
    /// Chest, shoulders and triceps.
    Push,
    /// Back and biceps.
    Pull,
    /// Legs.
    Legs,
}

impl Exercise {
    /// Every exercise of the plan.
    pub const ALL: [Self; 9] = [
        Self::BenchPress,
        Self::ShoulderPress,
        Self::TricepsPushdown,
        Self::BarbellRow,
        Self::LatPulldown,
        Self::DumbbellCurl,
        Self::Squat,
        Self::RomanianDeadlift,
        Self::CalfRaise,
    ];

    /// How it is trained.
    #[must_use]
    pub const fn scheme(self) -> Scheme {
        match self {
            Self::BenchPress | Self::BarbellRow | Self::Squat => Scheme {
                kit: Kit::Barbell,
                sets: 3,
                reps: (8, 10),
                rest_s: 150,
            },
            Self::RomanianDeadlift => Scheme {
                kit: Kit::Barbell,
                sets: 3,
                reps: (8, 10),
                rest_s: 120,
            },
            Self::ShoulderPress => Scheme {
                kit: Kit::Dumbbell,
                sets: 3,
                reps: (8, 10),
                rest_s: 120,
            },
            Self::LatPulldown => Scheme {
                kit: Kit::Machine,
                sets: 3,
                reps: (8, 10),
                rest_s: 90,
            },
            Self::DumbbellCurl => Scheme {
                kit: Kit::Dumbbell,
                sets: 2,
                reps: (10, 12),
                rest_s: 75,
            },
            Self::TricepsPushdown | Self::CalfRaise => Scheme {
                kit: Kit::Machine,
                sets: 2,
                reps: (10, 12),
                rest_s: 75,
            },
        }
    }
}

impl Day {
    /// The days, in the order they are trained.
    pub const ALL: [Self; 3] = [Self::Push, Self::Pull, Self::Legs];

    /// The day's exercises, the main lift first.
    #[must_use]
    pub const fn exercises(self) -> [Exercise; 3] {
        match self {
            Self::Push => [Exercise::BenchPress, Exercise::ShoulderPress, Exercise::TricepsPushdown],
            Self::Pull => [Exercise::BarbellRow, Exercise::LatPulldown, Exercise::DumbbellCurl],
            Self::Legs => [Exercise::Squat, Exercise::RomanianDeadlift, Exercise::CalfRaise],
        }
    }

    /// The lift whose results decide the cycle.
    #[must_use]
    pub const fn main_lift(self) -> Exercise {
        self.exercises()[0]
    }

    /// The day after this one.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Push => Self::Pull,
            Self::Pull => Self::Legs,
            Self::Legs => Self::Push,
        }
    }

    /// About how long the day takes, in minutes: the sets at 45 s each, the rests, and two minutes to change exercise.
    #[must_use]
    pub fn minutes(self) -> u32 {
        let seconds: u32 = self
            .exercises()
            .iter()
            .map(|e| {
                let scheme = e.scheme();
                u32::try_from(scheme.sets).unwrap_or(0) * (45 + scheme.rest_s) + 120
            })
            .sum();
        seconds.div_ceil(300) * 5
    }
}
