/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.956298
+ Revised: 	2026/12/23 07:49:43.956298
*/

//! Ending the session early: a quiet link that asks in place.

use dioxus::prelude::*;
use kartres_ui_shared::App;

/// The link, and the question it turns into.
#[component]
pub fn Quit(on_end: EventHandler) -> Element {
    let words = App::get().strings();
    let mut asking = use_signal(|| false);
    if !asking() {
        return rsx! {
            div { class: "centre",
                button { r#type: "button", class: "quiet", onclick: move |_| asking.set(true), {words.end_session} }
            }
        };
    }
    rsx! {
        div { class: "panel", role: "alert",
            div { {words.end_question} }
            div { class: "pair",
                button { r#type: "button", class: "act alt", onclick: move |_| on_end.call(()), {words.end_session} }
                button { r#type: "button", class: "act alt", onclick: move |_| asking.set(false), {words.keep_going} }
            }
        }
    }
}
