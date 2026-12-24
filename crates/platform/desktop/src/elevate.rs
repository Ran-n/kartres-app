/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:37:05.943865
+ Revised: 	2026/12/24 18:58:20.306226
*/

//! Starting a program as an administrator, which an installation for all users needs. Windows asks the person first;
//! a no comes back as an error, and nothing was started.

use std::io;
use std::path::Path;

#[cfg_attr(not(windows), expect(dead_code, reason = "only Windows asks for an administrator"))]
mod quote;
#[cfg(windows)]
mod windows;

/// Starts `program` as an administrator, on its own, and returns its process id.
///
/// # Errors
/// When the person says no to the prompt, or the system refuses to start it.
#[cfg(windows)]
pub fn launch_elevated_pid(program: &Path, arguments: &[String]) -> io::Result<u32> {
    windows::start(program, &quote::join_arguments(arguments))
}

/// Always fails here: only Windows has installations for all users.
///
/// # Errors
/// Always, with `Unsupported`, on this system.
#[cfg(not(windows))]
pub fn launch_elevated_pid(_program: &Path, _arguments: &[String]) -> io::Result<u32> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}
