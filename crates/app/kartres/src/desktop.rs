/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:21:53.687245
+ Revised: 	2026/12/24 12:39:11.670080
*/

//! The desktop's start and end: the window, and the updater's last step once it has closed.

use dioxus::desktop::tao::event::Event;
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use kartres_desktop::{RunningMark, offer_page, system_is_dark};
use kartres_ui_shared::{Theme, last_prefs};
use kartres_ui_workspace::Shell;

use crate::bundle::use_appended_assets;

/// Where Microsoft gives the web view out.
const WEB_VIEW_PAGE: &str = "https://developer.microsoft.com/microsoft-edge/webview2/#download";

/// Opens the app in a phone-shaped window without a menu bar. The web view keeps its own files beside the app's data.
pub fn start() {
    // `Kartres 0.1.0`, for the installer's test and whoever asks
    if std::env::args().any(|arg| arg == "--version") {
        println!(
            "{} {}",
            kartres_updater::APP_DISPLAY,
            kartres_updater::current_version()
        );
        return;
    }
    // a few Windows 10 computers lack it, and nothing of the app can show without it
    if let Err(err) = dioxus::desktop::wry::webview_version() {
        tracing::error!(%err, "there is no web view");
        let words = last_prefs().language().strings().updates.no_web_view;
        offer_page(kartres_updater::APP_DISPLAY, words, WEB_VIEW_PAGE);
        return;
    }
    // held until the process ends: the installer waits for it, and never replaces a running copy
    let _mark = RunningMark::hold().inspect_err(|err| tracing::warn!(%err, "the installer can't see this copy"));
    kartres_ui_updates::close_with(|| dioxus::desktop::window().close());
    let background = background();
    let config = Config::new()
        .with_window(window().with_background_color(background))
        .with_background_color(background)
        .with_menu(None)
        .with_custom_event_handler(|event, _| {
            if matches!(event, Event::LoopDestroyed) {
                kartres_ui_updates::closed();
            }
        });
    let config = match kartres_paths::data_dir() {
        Ok(dir) => config.with_data_directory(dir.join("webview")),
        Err(err) => {
            tracing::warn!(%err, "the web view keeps its files in its default folder");
            config
        }
    };
    dioxus::LaunchBuilder::desktop().with_cfg(config).launch(Root);
}

/// What the window and its web view paint until the first screen is drawn, white otherwise: the page's own colour (`--bg`
/// in forged.css), night or day as the app was left.
fn background() -> (u8, u8, u8, u8) {
    let dark = match last_prefs().theme {
        Theme::Night => true,
        Theme::Day => false,
        Theme::System => system_is_dark(),
    };
    if dark {
        (0x1b, 0x1a, 0x19, 0xff)
    } else {
        (0xe4, 0xdf, 0xd5, 0xff)
    }
}

/// `KARTRES_HIDDEN_WINDOW` keeps a debug build's window off the screen, for the tests.
fn window() -> WindowBuilder {
    let hidden = cfg!(debug_assertions) && std::env::var_os("KARTRES_HIDDEN_WINDOW").is_some();
    WindowBuilder::new()
        .with_title("Kartres")
        .with_visible(!hidden)
        .with_inner_size(LogicalSize::new(460.0, 860.0))
        .with_min_inner_size(LogicalSize::new(340.0, 560.0))
}

#[component]
fn Root() -> Element {
    use_appended_assets();
    rsx! { Shell {} }
}
