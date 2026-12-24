/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:59:43.745810
+ Revised: 	2026/12/24 12:39:17.228999
*/

//! Sessions: one under way, and one finished.

use crate::plan::minutes;
use crate::{Day, Exercise, Lift};
use kartres_training::{Cycle, Move, Scheme, SetRecord, Target};
use serde::{Deserialize, Serialize};

/// The state the person trains in. The log holds it as whether the day is a rough one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Condition {
    /// As any other day.
    #[default]
    Usual,
    /// Ill, hurt or badly slept: the session can win but never lose.
    Rough,
}

impl Condition {
    /// Whether it is as any other day.
    #[must_use]
    pub fn is_usual(&self) -> bool {
        *self == Self::Usual
    }
}

impl From<bool> for Condition {
    fn from(rough: bool) -> Self {
        if rough { Self::Rough } else { Self::Usual }
    }
}

impl From<Condition> for bool {
    fn from(condition: Condition) -> Self {
        condition == Condition::Rough
    }
}

/// A session under way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Live {
    /// Its id: the one of the record that began it.
    pub id: String,
    /// The day trained.
    pub day: Day,
    /// The state the person trains in.
    pub condition: Condition,
    /// When it began, in Unix seconds.
    pub started_at: i64,
    /// When something was last done in it.
    pub last_at: i64,
    /// The sets done, in order.
    pub sets: Vec<(Exercise, SetRecord)>,
    /// Whether it is the first after so long away that its loads were brought down.
    pub(crate) is_comeback: bool,
    pub(crate) lifts: Vec<(Lift, Target)>,
}

/// The set to do now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Upcoming {
    /// Its exercise.
    pub exercise: Exercise,
    /// How it is trained.
    pub scheme: Scheme,
    /// Whether its load is still being found.
    pub finding: bool,
    /// Which set of the exercise it is, from 1.
    pub number: usize,
    /// The load, in grams.
    pub load_g: u32,
    /// The reps.
    pub reps: u32,
}

/// A finished session and what it did to the mascot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// Its id: the one of the record that began it.
    pub id: String,
    /// The day trained.
    pub day: Day,
    /// The state the person trained in.
    pub condition: Condition,
    /// When it began, in Unix seconds.
    pub started_at: i64,
    /// When it ended.
    pub ended_at: i64,
    /// The sets done, in order.
    pub sets: Vec<(Exercise, SetRecord)>,
    /// What the mascot did.
    pub movement: Move,
    /// Where the mascot stood.
    pub before: Cycle,
    /// Where it stood afterwards.
    pub after: Cycle,
    /// The exercise that changed most against its mark, with the change in basis points; `None` on a first session.
    pub headline: Option<(Exercise, i64)>,
}

/// The next set of `lift`, after the ones `done`; `None` when it is over.
pub(crate) fn upcoming(lift: &Lift, target: &Target, done: &[SetRecord]) -> Option<Upcoming> {
    let (load_g, reps) = target.next_set(&lift.scheme, done)?;
    Some(Upcoming {
        exercise: lift.exercise,
        scheme: lift.scheme,
        finding: target.finding,
        number: done.len() + 1,
        load_g,
        reps,
    })
}

fn sets_of(sets: &[(Exercise, SetRecord)], exercise: Exercise) -> Vec<SetRecord> {
    let of = sets.iter().filter(|(e, _)| *e == exercise);
    of.map(|(_, set)| *set).collect()
}

impl Live {
    /// The set to do now, or `None` when every set of the day is done.
    #[must_use]
    pub fn upcoming(&self) -> Option<Upcoming> {
        let next = |(lift, target): &(Lift, Target)| upcoming(lift, target, &self.sets_of(lift.exercise));
        self.lifts.iter().find_map(next)
    }

    /// About how long the whole session takes, in minutes. The plan may have changed since it began.
    #[must_use]
    pub fn minutes(&self) -> u32 {
        minutes(self.lifts.iter().map(|(lift, _)| lift))
    }

    /// The sets of `exercise` done so far.
    #[must_use]
    pub fn sets_of(&self, exercise: Exercise) -> Vec<SetRecord> {
        sets_of(&self.sets, exercise)
    }
}

impl Session {
    /// How long it took, in minutes.
    #[must_use]
    pub fn minutes(&self) -> u32 {
        u32::try_from((self.ended_at - self.started_at).max(0) / 60).unwrap_or(u32::MAX)
    }

    /// The sets of `exercise`.
    #[must_use]
    pub fn sets_of(&self, exercise: Exercise) -> Vec<SetRecord> {
        sets_of(&self.sets, exercise)
    }

    /// The exercises done, in the order they came.
    #[must_use]
    pub fn exercises(&self) -> Vec<Exercise> {
        let mut done = Vec::new();
        for (exercise, _) in &self.sets {
            if !done.contains(exercise) {
                done.push(*exercise);
            }
        }
        done
    }
}
