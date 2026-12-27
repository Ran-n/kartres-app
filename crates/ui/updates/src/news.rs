/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:44.907764
+ Revised: 	2026/12/27 11:41:55.499405
*/

//! The message under every screen: a new version, its download, and what came of it.

use dioxus::prelude::*;
use kartres_i18n::fill;
use kartres_ui_shared::{App, open_page};

use crate::run::{Note, Stage, Updates};
use crate::{closing, say};

/// The updater's message, when it has one.
#[component]
pub fn News() -> Element {
    let updates = Updates::get();
    let shown = match updates.stage.read().clone() {
        Stage::Downloading(version, step) => {
            rsx! { Downloading { text: say::progress(&App::get().strings().updates, &version, step) } }
        }
        Stage::Ready(version) => rsx! { Ready { version: version.to_string() } },
        Stage::Idle | Stage::Checking if updates.note.read().is_some() => rsx! { Told {} },
        Stage::Idle | Stage::Checking => rsx! { Offered {} },
    };
    rsx! { {shown} }
}

/// The new version, unless its message was hidden.
#[component]
fn Offered() -> Element {
    let updates = Updates::get();
    let app = App::get();
    let words = app.strings().updates;
    let hidden = updates.hidden.read().clone();
    let Some(version) = updates
        .offer()
        .map(|o| o.release.version)
        .filter(|v| Some(v) != hidden.as_ref())
    else {
        return rsx! {};
    };
    let label = if cfg!(target_os = "android") {
        words.update_phone
    } else {
        words.update
    };
    let name = version.to_string();
    let hide = move |_| {
        let mut hidden = updates.hidden;
        hidden.set(Some(version.clone()));
    };
    rsx! {
        aside { class: "news", role: "status",
            p { {fill(words.available, &[&name])} }
            button { r#type: "button", class: "act", onclick: move |_| updates.update(app), {label} }
            div { class: "pair",
                // passed over there, nothing but this message could bring it back
                if !(updates.shut)() {
                    button { r#type: "button", class: "quiet", onclick: move |_| updates.skip(), {words.skip} }
                }
                button { r#type: "button", class: "quiet", onclick: hide, {words.hide} }
            }
        }
    }
}

#[component]
fn Downloading(text: String) -> Element {
    let updates = Updates::get();
    let words = App::get().strings().updates;
    rsx! {
        aside { class: "news", role: "status",
            p { {text} }
            button { r#type: "button", class: "quiet", onclick: move |_| updates.stop(), {words.cancel} }
        }
    }
}

/// The new version is in place, and waits for the end of the workout.
#[component]
fn Ready(version: String) -> Element {
    let words = App::get().strings().updates;
    rsx! {
        aside { class: "news", role: "status",
            p { {fill(words.waits, &[&version])} }
            button { r#type: "button", class: "quiet", onclick: move |_| closing::restart(), {words.restart} }
        }
    }
}

/// What came of an update.
#[component]
fn Told() -> Element {
    let mut updates = Updates::get();
    let words = App::get().strings().updates;
    let Some(note) = updates.note.read().clone() else {
        return rsx! {};
    };
    let (text, page) = match note {
        Note::Updated => (fill(words.updated, &[&updates.version().to_string()]), None),
        Note::Handed => (words.handed.to_owned(), None),
        Note::Allow => (words.allow.to_owned(), None),
        Note::Failed(version, page, err) => (say::failure(&words, &version, &err), Some(page)),
        Note::Stopped(setup) => {
            let log = setup.log.display().to_string();
            (
                fill(words.stopped, &[&setup.version.to_string(), &log]),
                Some(setup.page),
            )
        }
    };
    rsx! {
        aside { class: "news", role: "status",
            p { {text} }
            div { class: "pair",
                if let Some(page) = page {
                    button { r#type: "button", class: "quiet", onclick: move |_| open_page(&page), {words.page} }
                }
                button { r#type: "button", class: "quiet", onclick: move |_| updates.note.set(None), {words.hide} }
            }
        }
    }
}
