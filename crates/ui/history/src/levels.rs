/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:27:04.562693
+ Revised: 	2026/12/23 16:27:04.562693
*/

//! The levels won and lost, each with the mascot's moment to see again.

use dioxus::prelude::*;
use kartres_i18n::fill;
use kartres_training::Move;
use kartres_ui_shared::App;
use kartres_ui_shared::words::short_date;

#[component]
pub fn Levels(on_play: EventHandler<String>) -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings().history);
    let training = app.training();
    let training = training.read();
    let moments: Vec<_> = training
        .past
        .iter()
        .rev()
        .filter(|s| matches!(s.movement, Move::Adapted | Move::Regressed))
        .map(|s| (s.id.clone(), s.ended_at, s.movement, s.after.level.to_string()))
        .collect();
    if moments.is_empty() {
        return rsx! { p { class: "mute", {words.no_levels} } };
    }
    rsx! {
        div { class: "menu",
            for (id, at, movement, level) in moments {
                section { key: "{id}",
                    div { class: "line",
                        span { class: "name", {fill(if movement == Move::Adapted { words.level_up } else { words.level_down }, &[&level])} }
                        span { class: "value", {short_date(lang, at)} }
                    }
                    button { r#type: "button", class: "quiet under", onclick: move |_| on_play.call(id.clone()), {words.replay} }
                }
            }
        }
    }
}
