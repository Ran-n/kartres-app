/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:41.725286
+ Revised: 	2026/12/23 07:49:41.725286
*/

//! The JNI bridge to the running Android activity: `with_activity` attaches this thread to the VM and hands the
//! closure the JNI environment and the activity, so callers never touch raw pointers. Empty on other targets.

#[cfg(target_os = "android")]
mod bridge;

#[cfg(target_os = "android")]
pub use bridge::{JniError, with_activity};
