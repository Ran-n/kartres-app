/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.293433
+ Revised: 	2026/12/23 13:14:38.382329
*/

//! The training engine: pure rules, no clock, no storage, no network. The app and the server run the same crate, so
//! every number is an integer (grams, tenths of a rep, basis points): the same log gives the same plan on a phone, in
//! a browser and on the server.
//!
//! The log itself and the state it adds up to live in `kartres-workout`. The reasons behind the numbers are in the
//! product spec's section 4.

mod body;
pub mod cycle;
pub mod effort;
pub mod load;
pub mod progress;
pub mod score;
pub mod set;
pub mod strength;
pub mod time_off;

pub use cycle::{Adapted, Cycle, Move};
pub use effort::Feel;
pub use load::Kit;
pub use progress::{Scheme, Target};
pub use score::{Mark, Outcome};
pub use set::{SetRecord, SetReward};
