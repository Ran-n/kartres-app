/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:48.999176
+ Revised: 	2026/12/27 11:41:55.624430
*/

//! The web app's side: nothing, since the site always serves the newest version.

use dioxus::prelude::*;
use kartres_ui_shared::App;

/// Starts nothing.
pub fn use_updates(_app: App, _shut: ReadSignal<bool>) {}

/// Never has news.
#[component]
pub fn News() -> Element {
    rsx! {}
}

/// Has no line in Settings.
#[component]
pub fn UpdatesLine() -> Element {
    rsx! {}
}
