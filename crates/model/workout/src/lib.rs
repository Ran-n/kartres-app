/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.321872
+ Revised: 	2026/12/23 13:14:39.057221
*/

//! The workout log and the state it adds up to.
//!
//! The log is append-only: every plan made, session started, set finished and session ended is one [`Record`], with an id made on
//! the device. Everything else (loads, marks, the mascot's cycle, a session left open) is [`Training`], which the
//! records rebuild in order, on any device and on the server. Where the records are kept is `kartres-storage`'s
//! business.

mod exercise;
mod make;
mod plan;
mod profile;
mod record;
mod training;

pub use exercise::Exercise;
pub use plan::{Day, DayPlan, Lift, Plan, Swap};
pub use profile::{Area, Equipment, Experience, Goal, Profile};
pub use record::{Event, Record, RecordError};
pub use training::{ExerciseState, Live, Summary, Training, Upcoming};
