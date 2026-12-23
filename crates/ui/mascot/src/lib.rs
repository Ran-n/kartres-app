/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:42.886572
+ Revised: 	2026/12/23 13:14:40.039396
*/

//! The mascot. The figures, their turns and their sounds are the design demo's own code (`assets/mascot.js`), run
//! in a frame of its own so its styles and the app's never meet. The app speaks to it only through [`Mascot`]'s
//! place in the page and the commands below; it knows nothing about workouts.

mod command;
mod figures;
mod frame;

pub use command::{Sound, awaken, finish_session, rest_is_over, reward_set, sound, wake};
pub use figures::Figure;
pub use frame::Mascot;
