/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.321872
+ Revised: 	2026/12/23 15:31:02.553141
*/

//! The workout log and the state it adds up to.
//!
//! The log is append-only: every plan made, session started, set finished and session ended is one [`Record`], with an id made on
//! the device. Everything else (loads, marks, the mascot's cycle, a session left open) is [`Training`], which a
//! [`Journal`] rebuilds from the records, the same on every device. Where the records are kept is `kartres-storage`'s
//! business.

mod body_log;
mod exercise;
mod import;
mod journal;
mod listed;
mod make;
mod plan;
mod profile;
mod record;
mod session;
mod training;

pub use body_log::{Activity, Cardio, Weight};
pub use exercise::{Craft, Exercise};
pub use import::{WrittenDay, WrittenLift, plain_name, read_plan};
pub use journal::Journal;
pub use plan::{Day, DayPlan, Lift, Plan, Swap};
pub use profile::{Area, Equipment, Experience, Goal, Profile};
pub use record::{Event, Record, RecordError};
pub use session::{Condition, Live, Session, Upcoming};
pub use training::{ExerciseState, Training};
