/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.070065
+ Revised: 	2026/12/23 15:31:24.335948
*/

//! The rest: a ring that empties and breathes. At zero it nudges once; it never pushes on by itself.

use crate::icons::ClockFace;
use crate::quit::Quit;
use crate::session::seconds;
use dioxus::prelude::*;
use kartres_i18n::{clock, fill};
use kartres_ui_shared::words::{exercise_name, load_reps};
use kartres_ui_shared::{App, Rule};
use kartres_workout::Live;

/// The ring's length, with a radius of 45.
const RING: f64 = std::f64::consts::TAU * 45.0;

/// The rest between two sets.
#[component]
pub fn Rest(
    session: String,
    until: i64,
    on_more: EventHandler,
    on_next: EventHandler,
    on_end: EventHandler,
) -> Element {
    let app = App::get();
    let words = app.strings();
    let over = use_memo(use_reactive!(|until| app.now() >= until));
    use_effect(move || {
        if over() && app.prefs().peek().sound {
            kartres_ui_mascot::rest_is_over();
        }
    });
    let began = app.training().read().open(&session).map_or(0, |live| live.started_at);
    rsx! {
        main { class: "screen",
            div { class: "top",
                span { {words.rest} }
                span { class: "clock", ClockFace {} {clock(seconds(began, app.now()))} }
            }
            h1 { {if over() { words.rest_over } else { words.breathe }} }
            Rule {}
            div { class: "grow" }
            Ring { until }
            div { class: "grow" }
            NextSet { session }
            if over() {
                button { r#type: "button", class: "act", onclick: move |_| on_next.call(()), {words.begin} }
            } else {
                div { class: "pair",
                    button { r#type: "button", class: "act alt", onclick: move |_| on_more.call(()), {words.more_rest} }
                    button { r#type: "button", class: "act alt", onclick: move |_| on_next.call(()), {words.skip} }
                }
            }
            Quit { on_end }
        }
    }
}

/// The time left, or the time gone past the end.
#[component]
fn Ring(until: i64) -> Element {
    let app = App::get();
    let whole = use_hook(|| seconds(kartres_clock::now_unix(), until).max(1));
    let now = app.now();
    let left = seconds(now, until);
    let gone = RING * (1.0 - (f64::from(left) / f64::from(whole.max(left))));
    let time = if left == 0 {
        format!("+{}", clock(seconds(until, now)))
    } else {
        clock(left)
    };
    rsx! {
        div { class: if left == 0 { "ring over-time" } else { "ring" }, role: "timer",
            div { class: "halo" }
            svg { view_box: "0 0 96 96", "aria-hidden": "true",
                circle { cx: "48", cy: "48", r: "45", style: "stroke-width:3" }
                circle { class: "left", cx: "48", cy: "48", r: "45", style: "stroke-width:3;stroke-dasharray:{RING};stroke-dashoffset:{gone}" }
            }
            div { class: "num", {time} }
        }
    }
}

/// The only set ahead that is ever shown: the very next one.
#[component]
fn NextSet(session: String) -> Element {
    let app = App::get();
    let words = app.strings();
    let training = app.training();
    let training = training.read();
    let Some(next) = training.open(&session).and_then(Live::upcoming) else {
        return rsx! {};
    };
    rsx! {
        div { class: "panel",
            div { class: "over", {words.next} }
            strong { {fill(words.next_set, &[&exercise_name(words, &training, next.exercise), &next.number.to_string()])} }
            div { {load_reps(app.lang(), next.load_g, next.reps)} }
        }
    }
}
