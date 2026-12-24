/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:43.282478
+ Revised: 	2026/12/24 13:47:22.520468
*/

//! The mascot comes to life, over the whole screen, as the plan is made. A tap anywhere goes on.

use dioxus::prelude::*;
use kartres_ui_shared::App;

/// Plays it. The shell shows the mascot's frame meanwhile.
#[component]
pub fn Waking(on_done: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    // as it is now: syncing the new plan changes the account, and must not wake it again
    let mascot = use_hook(|| app.looks().mascot);
    use_effect(move || {
        let cycle = app.training().peek().cycle;
        kartres_ui_mascot::awaken(mascot, cycle, words.questions.ready);
    });
    rsx! {
        button { r#type: "button", class: "leave", "data-back": "", aria_label: words.questions.week, onclick: move |_| on_done.call(()) }
        p { class: "spoken", role: "status", {words.questions.ready} }
    }
}
