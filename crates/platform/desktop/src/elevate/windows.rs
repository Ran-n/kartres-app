/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:37:06.159952
+ Revised: 	2026/12/24 20:17:25.086410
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

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use crate::launch_elevated_pid;

    /// The release workflow runs it, where the user is an administrator already and Windows asks nothing. The updater
    /// keeps the installer open for reading as it starts it, so the program started here is held the same way.
    #[test]
    #[ignore = "asks for an administrator: cargo test -p kartres-desktop -- --ignored"]
    fn a_held_program_starts_elevated_with_its_arguments_whole() {
        const FILE_SHARE_READ: u32 = 1;
        let folder = tempfile::tempdir().expect("a folder");
        let program = folder.path().join("a program.exe");
        let system = PathBuf::from(std::env::var_os("SystemRoot").expect("Windows' folder")).join("System32");
        std::fs::copy(system.join("fsutil.exe"), &program).expect("a program of ours");
        let _held = File::options()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&program)
            .expect("held");
        let made = folder.path().join("made by it.txt");
        let arguments = ["file", "createnew", &made.to_string_lossy(), "7"].map(ToOwned::to_owned);

        let pid = launch_elevated_pid(&program, &arguments).expect("started");

        assert_ne!(pid, 0);
        let start = Instant::now();
        while !made.is_file() && start.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(std::fs::metadata(&made).expect("the file it was told to make").len(), 7);
    }
}
