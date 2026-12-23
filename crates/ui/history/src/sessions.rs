/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:27:04.878233
+ Revised: 	2026/12/23 16:27:04.878233
*/

//! The finished sessions, the last one first. Each opens to its sets.

use crate::Empty;
use crate::remove::Remove;
use dioxus::prelude::*;
use kartres_i18n::{Lang, fill};
use kartres_training::Move;
use kartres_ui_shared::App;
use kartres_ui_shared::words::{day_name, exercise_name, load_reps, move_name, short_date};
use kartres_workout::{Condition, Session};

/// The sessions shown at first, and added each time.
const PAGE: usize = 20;

#[component]
pub fn Sessions() -> Element {
    let app = App::get();
    let mut shown = use_signal(|| PAGE);
    let training = app.training();
    let past = &training.read().past;
    if past.is_empty() {
        return rsx! { Empty {} };
    }
    rsx! {
        div { class: "menu",
            for session in past.iter().rev().take(shown()) {
                One { key: "{session.id}", session: session.clone() }
            }
        }
        if past.len() > shown() {
            button { r#type: "button", class: "quiet", onclick: move |_| shown += PAGE, {app.strings().history.more} }
        }
    }
}

#[component]
fn One(session: Session) -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings());
    let mut open = use_signal(|| false);
    let training = app.training();
    let training = training.read();
    let mut about = vec![fill(words.history.minutes, &[&session.minutes().to_string()])];
    if session.movement != Move::Regressed {
        about.push(move_name(words, session.movement).trim_end_matches('.').into());
    }
    if session.condition == Condition::Rough {
        about.push(words.history.rough.into());
    }
    rsx! {
        section {
            button { r#type: "button", class: "line", aria_expanded: open(), onclick: move |_| open.toggle(),
                span { class: "name", {day_name(words, &training, session.day)} }
                span { class: "value", {short_date(lang, session.started_at)} }
            }
            if open() {
                div { class: "detail",
                    p { class: "mute", {about.join(" · ")} }
                    dl {
                        for exercise in session.exercises() {
                            div { key: "{exercise:?}",
                                dt { {exercise_name(words, &training, exercise)} }
                                dd { {sets(lang, &session, exercise)} }
                            }
                        }
                    }
                    Remove { record: session.id.clone() }
                }
            }
        }
    }
}

/// The sets of an exercise in a line, those alike together.
fn sets(lang: Lang, session: &Session, exercise: kartres_workout::Exercise) -> String {
    let sets = session.sets_of(exercise);
    let alike = sets.chunk_by(|a, b| (a.load_g, a.reps) == (b.load_g, b.reps));
    let text = |run: &[kartres_training::SetRecord]| {
        let one = load_reps(lang, run[0].load_g, run[0].reps);
        if run.len() == 1 {
            one
        } else {
            format!("{one} (×{})", run.len())
        }
    };
    alike.map(text).collect::<Vec<_>>().join(" · ")
}
