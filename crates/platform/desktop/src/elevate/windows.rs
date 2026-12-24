/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:37:06.159952
+ Revised: 	2026/12/24 18:58:20.402282
*/

//! The Win32 side of an elevated start: `ShellExecuteExW` with the `runas` verb.

use std::ffi::OsStr;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::GetProcessId;
use windows_sys::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Starts the program elevated and returns its process id. It returns once the person has answered: this copy is
/// closing, so the call may not be left to a thread that ends with it (`SEE_MASK_NOASYNC`).
pub fn start(program: &Path, parameters: &str) -> io::Result<u32> {
    let verb = wide(OsStr::new("runas"));
    let file = wide(program.as_os_str());
    let parameters = wide(OsStr::new(parameters));
    // SAFETY: an all-zero SHELLEXECUTEINFOW is valid (integers and null pointers); every field the call reads is set
    // below before it is made.
    #[expect(unsafe_code, reason = "a zeroed plain-data struct, filled in before ShellExecuteExW")]
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = u32::try_from(std::mem::size_of::<SHELLEXECUTEINFOW>()).unwrap_or(0);
    info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = parameters.as_ptr();
    info.nShow = SW_SHOWNORMAL;
    // SAFETY: `info` is fully initialised, and every string pointer is a NUL-terminated UTF-16 buffer that lives until
    // this call returns.
    #[expect(
        unsafe_code,
        reason = "ShellExecuteExW is the one call that starts a program elevated"
    )]
    let started = unsafe { ShellExecuteExW(&raw mut info) };
    if started == 0 {
        return Err(io::Error::last_os_error());
    }
    if info.hProcess.is_null() {
        return Err(io::Error::other("the installer started without a process"));
    }
    // SAFETY: with SEE_MASK_NOCLOSEPROCESS the handle is ours: open here, and closed once, after its only use.
    #[expect(
        unsafe_code,
        reason = "reads the id of the process started above, then releases its handle"
    )]
    let pid = unsafe {
        let pid = GetProcessId(info.hProcess);
        CloseHandle(info.hProcess);
        pid
    };
    Ok(pid)
}

/// NUL-terminated UTF-16, as the Win32 string parameters need.
fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain(Some(0)).collect()
}
