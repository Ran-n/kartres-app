/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:39.157423
+ Revised: 	2026/12/23 15:31:03.946150
*/

//! The plan: its training days in turn, and what each holds. Every day opens with its main lift, whose results decide
//! the cycle. `make.rs` makes one from a person's answers.

use crate::listed::listed;
use crate::{Area, Exercise, Experience, Goal};
use kartres_training::{Kit, Scheme};
use serde::{Deserialize, Serialize};

listed! {
/// The kinds of training day. A plan holds each at most once. The names in the log are these: new ones go last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Day {
    /// Chest, shoulders and triceps.
    Push,
    /// Back and biceps.
    Pull,
    /// Legs.
    Legs,
    /// The upper body.
    UpperA,
    /// The upper body, with other exercises.
    UpperB,
    /// The lower body.
    LowerA,
    /// The lower body, with other exercises.
    LowerB,
    /// The whole body.
    FullA,
    /// The whole body, with other exercises.
    FullB,
    /// The whole body, a third way.
    FullC,
}
}

/// An exercise in a plan, and how it is trained there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lift {
    /// The exercise.
    pub exercise: Exercise,
    /// Its sets, reps and rest.
    pub scheme: Scheme,
}

/// One training day of a plan. It holds at least one lift, the main one first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayPlan {
    /// Which day it is.
    pub day: Day,
    /// What the person calls it, when it is their own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What is done, in order.
    pub lifts: Vec<Lift>,
}

/// An exercise changed for the sake of a part that hurts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Swap {
    /// What the plan would have held.
    pub from: Exercise,
    /// What it holds instead; `None` when nothing safer trains the same.
    pub to: Option<Exercise>,
    /// The part it spares.
    pub area: Area,
}

/// A whole plan. The log keeps it whole, not only the answers behind it, so a later version that makes other plans
/// still reads the old sessions as they were.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    /// The days, in the order they are trained; at least one.
    pub days: Vec<DayPlan>,
    /// What was changed for the parts that hurt.
    #[serde(default)]
    pub swaps: Vec<Swap>,
    /// The main lifts that just gave way to a harder one, from and to.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub harder: Vec<(Exercise, Exercise)>,
    /// The sessions won that fill a cycle, when the person sets them; the results decide otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycle: Option<u32>,
    /// Whether the person wrote it: the app then never changes its exercises.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own: bool,
}

impl Plan {
    /// Push, pull and legs in the gym: the plan of a log from before onboarding.
    #[must_use]
    pub fn starter() -> Self {
        use Exercise::{
            BarbellRow, BenchPress, CalfRaise, DumbbellCurl, LatPulldown, RomanianDeadlift, ShoulderPress, Squat,
            TricepsPushdown,
        };
        let day = |day, exercises: [Exercise; 3]| DayPlan {
            day,
            name: None,
            lifts: exercises.map(|e| e.lift(Goal::Muscle, Experience::New)).to_vec(),
        };
        Self {
            days: vec![
                day(Day::Push, [BenchPress, ShoulderPress, TricepsPushdown]),
                day(Day::Pull, [BarbellRow, LatPulldown, DumbbellCurl]),
                day(Day::Legs, [Squat, RomanianDeadlift, CalfRaise]),
            ],
            ..Self::default()
        }
    }

    /// What `day` holds, or `None` when it isn't in this plan.
    #[must_use]
    pub fn day(&self, day: Day) -> Option<&DayPlan> {
        self.days.iter().find(|d| d.day == day)
    }

    /// The day after `day`; the first one when `day` isn't in this plan.
    #[must_use]
    pub fn after(&self, day: Day) -> Option<Day> {
        let next = self.days.iter().position(|d| d.day == day).map_or(0, |i| i + 1);
        self.days.get(next).or_else(|| self.days.first()).map(|d| d.day)
    }

    /// Every lift of every day; one that comes on two days comes twice.
    pub fn lifts(&self) -> impl Iterator<Item = Lift> {
        self.days.iter().flat_map(|d| d.lifts.iter().copied())
    }

    /// The lifts whose results decide the cycle.
    pub fn main_lifts(&self) -> impl Iterator<Item = Exercise> {
        self.days.iter().filter_map(DayPlan::main_lift)
    }
}

impl DayPlan {
    /// The lift whose results decide the cycle.
    #[must_use]
    pub fn main_lift(&self) -> Option<Exercise> {
        self.lifts.first().map(|l| l.exercise)
    }

    /// About how long the day takes, in minutes.
    #[must_use]
    pub fn minutes(&self) -> u32 {
        minutes(self.lifts.iter())
    }
}

/// About how long `lifts` take, in minutes: the sets at 45 s each, the rests, and two minutes to change exercise.
pub(crate) fn minutes<'a>(lifts: impl Iterator<Item = &'a Lift>) -> u32 {
    let seconds: u32 = lifts
        .map(|l| u32::try_from(l.scheme.sets).unwrap_or(0) * (45 + l.scheme.rest_s) + 120)
        .sum();
    seconds.div_ceil(300) * 5
}

impl Exercise {
    /// One of the app's exercises as someone with this goal and experience trains it.
    pub(crate) fn lift(self, goal: Goal, experience: Experience) -> Lift {
        Lift {
            exercise: self,
            scheme: self.scheme(self.kit().unwrap_or(Kit::Machine), goal, experience),
        }
    }
}
