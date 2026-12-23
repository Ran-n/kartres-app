/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:43.391256
+ Revised: 	2026/12/23 15:31:12.150777
*/

//! The week in short: each training day with its first lifts, and what was changed for the parts that hurt.

use dioxus::prelude::*;
use kartres_i18n::{Strings, fill};
use kartres_ui_shared::words::{area_name, day_name, exercise_name};
use kartres_ui_shared::{App, Rule};
use kartres_workout::{DayPlan, Swap, Training};

/// The lifts of a day that are named.
const NAMED: usize = 2;

/// The plan just made.
#[component]
pub fn Week(on_begin: EventHandler, on_later: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    let training = app.training();
    let training = training.read();
    let days = training.profile.as_ref().map_or(0, |p| p.days).to_string();
    rsx! {
        main { class: "screen",
            h1 { {words.questions.week} }
            div { class: "mute", {fill(words.questions.days_a_week, &[&days])} }
            Rule {}
            div { class: "week",
                for day in &training.plan.days {
                    div { key: "{day.day:?}",
                        h2 { {day_name(words, &training, day.day)} }
                        div { class: "mute", {main_lifts(words, &training, day)} }
                    }
                }
            }
            if !training.plan.swaps.is_empty() {
                div { class: "panel",
                    div { class: "over", {words.questions.swapped} }
                    for swap in &training.plan.swaps {
                        div { key: "{swap:?}", {swapped(words, &training, *swap)} }
                    }
                }
            }
            div { class: "grow" }
            button { r#type: "button", class: "act", onclick: move |_| on_begin.call(()), {words.begin} }
            div { class: "centre",
                button { r#type: "button", class: "quiet", "data-back": "", onclick: move |_| on_later.call(()), {words.questions.later} }
            }
        }
    }
}

fn main_lifts(words: &Strings, training: &Training, day: &DayPlan) -> String {
    let names = day
        .lifts
        .iter()
        .take(NAMED)
        .map(|l| exercise_name(words, training, l.exercise));
    names.collect::<Vec<_>>().join(" · ")
}

fn swapped(words: &Strings, training: &Training, swap: Swap) -> String {
    let from = exercise_name(words, training, swap.from);
    let change = match swap.to {
        Some(to) => format!("{from} → {}", exercise_name(words, training, to)),
        None => fill(words.questions.left_out, &[&from]),
    };
    format!("{change} ({})", area_name(words, swap.area).to_lowercase())
}
