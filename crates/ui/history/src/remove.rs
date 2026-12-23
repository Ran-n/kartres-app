/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:27:04.783748
+ Revised: 	2026/12/23 16:27:04.783748
*/

//! Taking an entry back: a quiet button that asks to be touched again.

use dioxus::prelude::*;
use kartres_ui_shared::App;
use kartres_workout::Event;

/// Removes the record with this id.
#[component]
pub fn Remove(record: String) -> Element {
    let app = App::get();
    let words = app.strings().history;
    let mut asked = use_signal(|| false);
    let press = move |_| {
        if asked() {
            app.log(Event::Removed { record: record.clone() });
        } else {
            asked.set(true);
        }
    };
    rsx! {
        button { r#type: "button", class: "quiet", aria_live: "polite", onclick: press, {if asked() { words.remove_sure } else { words.remove }} }
    }
}
