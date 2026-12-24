/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.293433
+ Revised: 	2026/12/24 12:39:15.071550
*/

//! The training engine: pure rules, no clock, no storage, no network. Every device of an
//! account works the same log out for itself, so every number is an integer (grams, tenths of a rep, basis points): the
//! same log gives the same plan on a phone, on a computer and in a browser.
//!
//! The log itself and the state it adds up to live in `kartres-workout`. The reasons behind the numbers are in
//! `docs/design-decisions.md`.

mod body;
pub mod cycle;
pub mod effort;
pub mod load;
pub mod progress;
pub mod rules;
pub mod score;
pub mod set;
pub mod strength;
pub mod time_off;

pub use cycle::{Adapted, Cycle, Ground, Move};
pub use effort::Feel;
pub use load::Kit;
pub use progress::{Scheme, Target};
pub use rules::Rules;
pub use score::{Mark, Outcome, Strictness};
pub use set::{SetRecord, SetReward};
