/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.648447
+ Revised: 	2026/12/23 16:27:03.560031
*/

//! The session's end: the mascot has the whole screen and plays the result. Nothing else is drawn; a tap anywhere
//! leaves.

use dioxus::prelude::*;
use kartres_clock::now_unix;
use kartres_i18n::{Lang, fill, percent};
use kartres_training::Move;
use kartres_ui_shared::App;
use kartres_ui_shared::words::{exercise_name, move_name};
use kartres_workout::{Session, Training};

/// Seconds before a tap leaves, so the tap that answered the last set can't skip the result.
const GUARD_S: i64 = 2;

/// Plays the result over the whole screen.
#[component]
pub fn SessionEnd(id: String, on_done: EventHandler) -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings());
    let began = use_hook(now_unix);
    let training = app.training();
    let said = use_hook(|| {
        let training = training.peek();
        let session = training.session(&id)?;
        let word = move_name(words, session.movement).trim_end_matches('.');
        Some((word, note(lang, &training, session)))
    });
    let playing = said.clone();
    use_effect(move || {
        if let (Some(session), Some((word, note))) = (training.peek().session(&id), &playing) {
            kartres_ui_mascot::finish_session(session, word, note);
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

/// The line under the figure: the harder exercise an adaptation brings, else the lift that changed most.
fn note(lang: Lang, training: &Training, session: &Session) -> String {
    let words = lang.strings();
    let newest = training.past.last().is_some_and(|last| last.id == session.id);
    let harder = training
        .plan
        .harder
        .first()
        .filter(|_| newest && session.movement == Move::Adapted);
    if let Some((from, to)) = harder {
        let name = |exercise| exercise_name(words, training, exercise);
        return fill(words.harder, &[&name(*to), &name(*from)]);
    }
    let Some((exercise, change)) = session.headline else {
        return words.first_mark.into();
    };
    let name = &exercise_name(words, training, exercise);
    match change {
        10.. => fill(words.up_by, &[name, &percent(lang, change)]),
        ..=-10 => fill(words.down_by, &[name, &percent(lang, change)]),
        _ => fill(words.steady, &[name]),
    }
}
