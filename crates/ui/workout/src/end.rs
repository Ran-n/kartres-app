/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.648447
+ Revised: 	2026/12/23 13:36:51.682419
*/

//! The session's end: the mascot has the whole screen and plays the result. Nothing else is drawn; a tap anywhere
//! leaves.

use dioxus::prelude::*;
use kartres_clock::now_unix;
use kartres_i18n::{Lang, Strings, fill, percent};
use kartres_training::Move;
use kartres_ui_shared::App;
use kartres_ui_shared::words::exercise_name;
use kartres_workout::Summary;

/// Seconds before a tap leaves, so the tap that answered the last set can't skip the result.
const GUARD_S: i64 = 2;

/// Plays the result over the whole screen.
#[component]
pub fn SessionEnd(on_done: EventHandler) -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings());
    let began = use_hook(now_unix);
    let training = app.training();
    let said = use_hook(|| {
        let training = training.peek();
        training
            .summary
            .as_ref()
            .map(|s| (word(words, s.movement).trim_end_matches('.'), headline(lang, s)))
    });
    let playing = said.clone();
    use_effect(move || {
        if let (Some(summary), Some((word, note))) = (&training.peek().summary, &playing) {
            kartres_ui_mascot::finish_session(summary, word, note);
        }
    });
    let leave = move |_| {
        if now_unix() - began >= GUARD_S {
            on_done.call(());
        }
    };
    rsx! {
        button { r#type: "button", class: "leave", "data-back": "", aria_label: words.done, onclick: leave }
        if let Some((word, note)) = said {
            p { class: "spoken", role: "status", "{word}. {note}" }
        }
    }
}

fn word(words: &Strings, movement: Move) -> &'static str {
    match movement {
        Move::Charged => words.charged,
        Move::Adapted => words.adapted,
        Move::Held => words.held,
        Move::Slipped => words.slipped,
    }
}

fn headline(lang: Lang, summary: &Summary) -> String {
    let words = lang.strings();
    let Some((exercise, change)) = summary.headline else {
        return words.first_mark.into();
    };
    let name = exercise_name(words, exercise);
    match change {
        10.. => fill(words.up_by, &[name, &percent(lang, change)]),
        ..=-10 => fill(words.down_by, &[name, &percent(lang, change)]),
        _ => fill(words.steady, &[name]),
    }
}
