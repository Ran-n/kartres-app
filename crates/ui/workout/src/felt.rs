/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.701586
+ Revised: 	2026/12/24 12:39:45.286677
*/

//! How the set felt: five steps, easiest on top. One tap answers.

use crate::icons::FeelDisc;
use crate::session::Draft;
use dioxus::prelude::*;
use kartres_training::Feel;
use kartres_ui_shared::words::{exercise_name, feel_name, load_reps};
use kartres_ui_shared::{App, Rule};

/// The question after every set.
#[component]
pub fn Felt(draft: Draft, on_feel: EventHandler<Feel>, on_back: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    // people who write their own routine think in reps in reserve
    let own = app.training().read().plan.own;
    rsx! {
        main { class: "screen",
            div { class: "top",
                span { {exercise_name(words, &app.training().read(), draft.plan.exercise)} }
                span { {load_reps(app.lang(), draft.load_g, draft.reps)} }
            }
            h1 { {words.how_felt} }
            if own {
                p { class: "mute reserve", {words.pro.reserve} }
            }
            Rule {}
            div { class: "grow" }
            div { class: "feels",
                for feel in Feel::ALL {
                    button { key: "{feel as usize}", r#type: "button", onclick: move |_| on_feel.call(feel),
                        FeelDisc { feel }
                        span { {feel_name(words, feel)} }
                        if own {
                            span { class: "reserve", {words.pro.reserves[feel as usize]} }
                        }
                    }
                }
            }
            div { class: "grow" }
            if app.prefs().read().sound {
                p { class: "mute centre", {words.feel_hint} }
            }
            div { class: "centre",
                button { r#type: "button", class: "quiet", "data-back": "", onclick: move |_| on_back.call(()), {words.back} }
            }
        }
    }
}
