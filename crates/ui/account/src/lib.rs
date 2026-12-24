/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:14.231570
+ Revised: 	2026/12/24 13:47:21.196807
*/

//! The account's screens: the first one, where it is made or entered; the recovery code, shown once; and the one in
//! Settings, where it is looked after and left.

mod code;
mod fetch;
mod field;
mod manage;
mod part;
mod refusal;
mod welcome;

pub use code::Code;
pub use fetch::Fetch;
pub use manage::Manage;
pub use welcome::Welcome;
