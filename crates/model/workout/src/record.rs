/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.446931
+ Revised: 	2026/12/23 15:31:04.437209
*/

//! One line of the log.

use crate::{Activity, Condition, Craft, Day, Exercise, Plan, Profile};
use kartres_training::SetRecord;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// What happened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// The person answered onboarding, and a plan was made.
    Planned {
        /// Their answers.
        profile: Profile,
        /// The plan made from them.
        plan: Plan,
    },
    /// The person said what they usually lift, before their first set of an exercise.
    Known {
        /// The exercise.
        exercise: Exercise,
        /// The load, in grams.
        load_g: u32,
    },
    /// A session began. Its record's id is the session's.
    Started {
        /// The day trained.
        day: Day,
        /// The state the person trains in: a rough day never counts as a decline.
        #[serde(default, rename = "rough", skip_serializing_if = "Condition::is_usual")]
        condition: Condition,
    },
    /// A set was finished and answered.
    Set {
        /// Its session.
        session: String,
        /// The exercise.
        exercise: Exercise,
        /// The set.
        set: SetRecord,
    },
    /// The session ended.
    Ended {
        /// The session.
        session: String,
    },
    /// The person made an exercise of their own, or changed it.
    Crafted(Craft),
    /// The person weighed themselves.
    Weighed {
        /// Their weight, in grams.
        grams: u32,
    },
    /// Some cardio was done.
    Cardio {
        /// What was done.
        activity: Activity,
        /// For how long.
        minutes: u32,
        /// How far, in metres; 0 when it isn't known.
        #[serde(default)]
        metres: u32,
    },
    /// Another record is taken back: a session goes with its sets.
    Removed {
        /// Its id.
        record: String,
    },
    /// A kind of a later version, kept as it came and skipped.
    #[serde(untagged)]
    Newer(Map<String, Value>),
}

/// An event with its identity and its moment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// Made on the device, unique everywhere: syncing the same record twice changes nothing.
    pub id: String,
    /// When, in Unix seconds.
    pub at: i64,
    /// What.
    pub event: Event,
}

impl Record {
    /// The order records are replayed in, the same on every device.
    pub(crate) fn order(&self) -> (i64, &str) {
        (self.at, &self.id)
    }
}

/// A line that is not a record.
#[derive(Debug, thiserror::Error)]
#[error("not a workout record: {0}")]
pub struct RecordError(#[from] serde_json::Error);

impl Record {
    /// The record as one line of JSON.
    ///
    /// # Errors
    /// [`RecordError`] when it can't be written as JSON.
    pub fn to_line(&self) -> Result<String, RecordError> {
        Ok(serde_json::to_string(self)?)
    }

    /// The record a line holds.
    ///
    /// # Errors
    /// [`RecordError`] when the line is anything else.
    pub fn from_line(line: &str) -> Result<Self, RecordError> {
        Ok(serde_json::from_str(line)?)
    }
}
