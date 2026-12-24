/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:43.195553
+ Revised: 	2026/12/24 13:47:23.459384
*/

//! The updates in Settings: the version running, what the last check found, and the choices.

use dioxus::prelude::*;
use kartres_i18n::{Lang, fill};
use kartres_ui_shared::{App, Fold, words::short_date};

use crate::run::{Stage, Updates};
use crate::say;

/// The line that unfolds the updates.
#[component]
pub fn UpdatesLine() -> Element {
    let updates = Updates::get();
    let words = App::get().strings().updates;
    let newest = updates
        .offer()
        .map_or_else(|| updates.version(), |offer| offer.release.version);
    rsx! {
        Fold { name: words.title, value: newest.to_string(),
            if updates.is_release() {
                Choices {}
            } else {
                p { class: "mute", {words.source} }
            }
        }
    }
}

#[component]
fn Choices() -> Element {
    let updates = Updates::get();
    let app = App::get();
    let words = app.strings().updates;
    let memory = updates.memory.read().clone();
    let stage = updates.stage.read().clone();
    let running = updates.version();
    let waiting = memory.waiting(&running);
    let said = match &stage {
        Stage::Idle => {
            let checked = memory.checked_at.map(|at| when(app.lang(), at));
            say::status(&words, updates.found.read().as_ref(), checked.as_deref(), waiting)
        }
        Stage::Checking => words.checking.to_owned(),
        Stage::Downloading(version, step) => say::progress(&words, version, *step),
        Stage::Ready(version) => fill(words.waits, &[&version.to_string()]),
    };
    let skipped = memory.skipped.clone();
    let asked = skipped.clone();
    rsx! {
        p { class: "mute", role: "status", {said} }
        button { r#type: "button", aria_pressed: memory.automatic, onclick: move |_| updates.remember(|m| m.automatic = !m.automatic), {words.automatic} }
        if let Some(version) = skipped {
            button { r#type: "button", class: "quiet", onclick: move |_| updates.unskip(), {fill(words.unskip, &[&version.to_string()])} }
        }
        button { r#type: "button", class: "act alt", disabled: stage != Stage::Idle, onclick: move |_| updates.check(asked.clone()), {words.check} }
    }
}

/// The time of day at `at`, after its date when it wasn't today.
fn when(lang: Lang, at: i64) -> String {
    let time = kartres_clock::time_of(at);
    if kartres_clock::days_between(at, kartres_clock::now_unix()) == 0 {
        time
    } else {
        format!("{} {time}", short_date(lang, at))
    }
}
