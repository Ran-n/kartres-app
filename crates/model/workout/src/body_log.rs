/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:59:43.208833
+ Revised: 	2026/12/23 14:59:43.208833
*/

//! What is logged beside training: body weight and cardio.

use serde::{Deserialize, Serialize};

/// A kind of cardio. The names in the log are these: new ones go last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[expect(missing_docs, reason = "the names say it all")]
pub enum Activity {
    Running,
    Walking,
    Cycling,
    Rowing,
    Elliptical,
    Swimming,
    Other,
}

impl Activity {
    /// Every kind, in order: the texts hold a name for each.
    pub const ALL: [Self; 7] = [
        Self::Running,
        Self::Walking,
        Self::Cycling,
        Self::Rowing,
        Self::Elliptical,
        Self::Swimming,
        Self::Other,
    ];
}

/// A body weight on a day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Weight {
    /// Its record's id.
    pub id: String,
    /// When, in Unix seconds.
    pub at: i64,
    /// The weight, in grams.
    pub grams: u32,
}

/// Some cardio.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cardio {
    /// Its record's id.
    pub id: String,
    /// When, in Unix seconds.
    pub at: i64,
    /// What was done.
    pub activity: Activity,
    /// For how long.
    pub minutes: u32,
    /// How far, in metres; 0 when it isn't known.
    pub metres: u32,
}
