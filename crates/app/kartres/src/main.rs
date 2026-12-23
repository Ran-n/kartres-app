/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:38.679991
+ Revised: 	2026/12/23 08:00:47.647130
*/

//! Kartres, the adaptive gym app. This crate only starts it on each platform.

// a release on Windows is a windowed program: no console opens beside it
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use kartres_ui_workspace::Shell;

fn main() {
    #[cfg(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android"))))]
    desktop();
    #[cfg(not(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android")))))]
    dioxus::launch(Shell);
}

/// A phone-shaped window, without the menu bar. The web view keeps its own files beside the app's data.
/// `KARTRES_HIDDEN_WINDOW` keeps a debug build's window off the screen, for the tests.
#[cfg(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android"))))]
fn desktop() {
    use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
    let hidden = cfg!(debug_assertions) && std::env::var_os("KARTRES_HIDDEN_WINDOW").is_some();
    let window = WindowBuilder::new()
        .with_title("Kartres")
        .with_visible(!hidden)
        .with_inner_size(LogicalSize::new(460.0, 860.0))
        .with_min_inner_size(LogicalSize::new(340.0, 560.0));
    let config = Config::new().with_window(window).with_menu(None);
    let config = match kartres_paths::data_dir() {
        Ok(dir) => config.with_data_directory(dir.join("webview")),
        Err(err) => {
            tracing::warn!(%err, "the web view keeps its files in its default folder");
            config
        }
    };
    dioxus::LaunchBuilder::desktop().with_cfg(config).launch(Shell);
}
