/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:31:58.752122
+ Revised: 	2026/12/23 15:31:58.752122
*/

//! Where the server is: this computer's in a debug build, the real one in a release.
//!
//! A debug build can be sent elsewhere, for the tests: by `KARTRES_SERVER` in the environment, or by the browser's
//! `kartres-server` key on the web.

const RELEASE: &str = "https://api.kartres.breren.com";
const DEBUG: &str = "http://127.0.0.1:8092";

pub fn base() -> String {
    if cfg!(debug_assertions) {
        elsewhere().unwrap_or_else(|| DEBUG.into())
    } else {
        RELEASE.into()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn elsewhere() -> Option<String> {
    std::env::var("KARTRES_SERVER").ok()
}

#[cfg(target_arch = "wasm32")]
fn elsewhere() -> Option<String> {
    let storage = web_sys::window()?.local_storage().ok()??;
    storage.get_item("kartres-server").ok()?
}
