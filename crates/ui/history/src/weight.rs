/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:27:05.066786
+ Revised: 	2026/12/23 22:26:54.368524
*/

//! Body weight: today's, and how it went.

use crate::Empty;
use crate::chart::{Chart, Point};
use crate::remove::Remove;
use dioxus::prelude::*;
use kartres_i18n::{grams, kilos};
use kartres_ui_shared::words::short_date;
use kartres_ui_shared::{App, TextLine, use_typed};
use kartres_workout::Event;

/// The entries listed.
const LISTED: usize = 30;

#[component]
pub fn BodyWeight() -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings().history);
    let training = app.training();
    let last = training.peek().weights.last().map(|w| kilos(lang, w.grams));
    let typed = use_typed(|| last.unwrap_or_default());
    let submit = move |event: FormEvent| {
        event.prevent_default();
        if let Some(grams) = grams(&typed.peek()) {
            app.log(Event::Weighed { grams });
        }
    };
    let weights = &training.read().weights;
    let points = weights.iter().map(|w| Point {
        at: w.at,
        value: f64::from(w.grams) / 1_000.0,
        text: format!("{} kg", kilos(lang, w.grams)),
    });
    rsx! {
        form { class: "fields", onsubmit: submit,
            label { class: "field",
                span { class: "over", {words.weigh} " (kg)" }
                TextLine { typed, inputmode: "decimal" }
            }
            button { r#type: "submit", class: "act", disabled: grams(&typed.get()).is_none(), {words.save} }
        }
        if weights.is_empty() {
            Empty {}
        }
        Chart { name: words.weight, points: points.collect::<Vec<_>>() }
        ul { class: "plain entries",
            for weight in weights.iter().rev().take(LISTED) {
                li { key: "{weight.id}",
                    span { "{kilos(lang, weight.grams)} kg" }
                    span { class: "mute", {short_date(lang, weight.at)} }
                    Remove { record: weight.id.clone() }
                }
            }
        }
    }
}
