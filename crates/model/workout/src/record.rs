/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.446931
+ Revised: 	2026/12/23 07:49:41.446931
*/

//! One line of the log.

use crate::{Day, Exercise};
use kartres_training::SetRecord;
use serde::{Deserialize, Serialize};

/// What happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// A session began.
    Started {
        /// The day trained.
        day: Day,
    },
    /// A set was finished and answered.
    Set {
        /// The exercise.
        exercise: Exercise,
        /// The set.
        set: SetRecord,
    },
    /// The session ended.
    Ended,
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
