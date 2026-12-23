/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.321872
+ Revised: 	2026/12/23 07:49:41.321872
*/

//! The workout log and the state it adds up to.
//!
//! The log is append-only: every started session, finished set and ended session is one [`Record`], with an id made on
//! the device. Everything else (loads, marks, the mascot's cycle, a session left open) is [`Training`], which the
//! records rebuild in order, on any device and on the server. Where the records are kept is `kartres-storage`'s
//! business.

mod plan;
mod record;
mod training;

pub use plan::{Day, Exercise};
pub use record::{Event, Record, RecordError};
pub use training::{ExerciseState, Live, Summary, Training, Upcoming};
