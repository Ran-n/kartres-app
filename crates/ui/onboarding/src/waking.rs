/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:43.282478
+ Revised: 	2026/12/23 13:36:51.562395
*/

//! The mascot comes to life, over the whole screen, as the plan is made. A tap anywhere goes on.

use dioxus::prelude::*;
use kartres_ui_shared::App;

/// Plays it. The shell shows the mascot's frame meanwhile.
#[component]
pub fn Waking(on_done: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    use_effect(move || {
        kartres_ui_mascot::awaken(app.prefs().peek().mascot, app.strings().questions.ready);
    });
    rsx! {
        button { r#type: "button", class: "leave", "data-back": "", aria_label: words.questions.week, onclick: move |_| on_done.call(()) }
        p { class: "spoken", role: "status", {words.questions.ready} }
    }
}
