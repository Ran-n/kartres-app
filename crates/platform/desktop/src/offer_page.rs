/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:55:16.882927
+ Revised: 	2026/12/24 11:55:16.882927
*/

//! A message of the system's own, for when the app can't open its window.

/// Shows `text` and waits; OK opens `page` in the browser. On other systems it is only logged.
pub fn offer_page(title: &str, text: &str, page: &str) {
    #[cfg(windows)]
    windows::offer_page(title, text, page);
    #[cfg(not(windows))]
    tracing::error!(title, page, "{text}");
}

#[cfg(windows)]
mod windows {
    use std::ptr::null_mut;

    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{IDOK, MB_ICONWARNING, MB_OKCANCEL, MessageBoxW, SW_SHOWNORMAL};

    pub(super) fn offer_page(title: &str, text: &str, page: &str) {
        let [title, text, page, open] = [title, text, page, "open"].map(wide);
        #[expect(
            unsafe_code,
            reason = "both strings end in a zero and outlive the call; no owner window is given"
        )]
        let pressed = unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_OKCANCEL | MB_ICONWARNING) };
        if pressed != IDOK {
            return;
        }
        #[expect(
            unsafe_code,
            reason = "the strings end in a zero and outlive the call; the rest may be null"
        )]
        let opened = unsafe {
            ShellExecuteW(
                null_mut(),
                open.as_ptr(),
                page.as_ptr(),
                null_mut(),
                null_mut(),
                SW_SHOWNORMAL,
            )
        };
        // the documented answer: above 32 when it worked
        if opened as usize <= 32 {
            tracing::error!(code = opened as usize, "the page could not be opened");
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }
}
