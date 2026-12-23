/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:43.171807
+ Revised: 	2026/12/23 13:14:43.171807
*/

//! Onboarding: one question a screen, then the mascot wakes, then the week in short. It answers with a profile; the
//! shell keeps it in the log and moves between the screens.

mod ask;
mod waking;
mod week;

pub use ask::Onboarding;
pub use waking::Waking;
pub use week::Week;
