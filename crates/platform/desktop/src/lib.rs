/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:21:59.074205
+ Revised: 	2026/12/24 12:39:19.268704
*/

//! What the updater needs from the desktop: replacing the running program, starting a program that outlives this one,
//! the installed-app record the installer's running mark, and a message before
//! the app has a window. Knows nothing of releases or signatures.

mod fresh;
mod launch;
mod leftovers;
mod offer_page;
mod probe;
mod process;
mod record;
mod replace;
mod running_mark;
mod scheme;
mod swap;

pub use fresh::{copy_fresh, create_fresh};
pub use launch::{launch_detached, launch_detached_pid};
pub use leftovers::remove_leftovers;
pub use offer_page::offer_page;
pub use probe::probe_beside;
pub use process::process_running_since;
pub use record::{RecordFields, UninstallEntry};
pub use replace::{replace_program, schedule_removal};
pub use running_mark::{RUNNING_MUTEX, RunningMark, folder_mutex_name};
pub use scheme::system_is_dark;
pub use swap::{ASIDE, STAGED, StdOps, SwapOps, sibling, swap_in};
