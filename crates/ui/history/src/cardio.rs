/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:27:04.340506
+ Revised: 	2026/12/23 16:27:04.340506
*/

//! Cardio: what was done today, and before.

use crate::Empty;
use crate::remove::Remove;
use dioxus::prelude::*;
use kartres_i18n::{Lang, fill, grams, kilos};
use kartres_ui_shared::App;
use kartres_ui_shared::words::short_date;
use kartres_workout::{Activity, Cardio, Event};

/// The entries listed.
const LISTED: usize = 50;
/// The longest that is taken as meant.
const MOST_MINUTES: u32 = 24 * 60;

#[component]
pub fn CardioLog() -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings().history);
    let mut activity = use_signal(|| 0_usize);
    let mut minutes = use_signal(String::new);
    let mut distance = use_signal(String::new);
    let read = use_memo(move || {
        let long: u32 = minutes
            .read()
            .trim()
            .parse()
            .ok()
            .filter(|m| (1..=MOST_MINUTES).contains(m))?;
        // a kilometre has as many metres as a kilo has grams
        let far = distance.read();
        let far = if far.trim().is_empty() { Some(0) } else { grams(&far) };
        Some((long, far?))
    });
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let Some((long, metres)) = read() else { return };
        app.log(Event::Cardio {
            activity: Activity::ALL[activity()],
            minutes: long,
            metres,
        });
        minutes.set(String::new());
        distance.set(String::new());
    };
    let training = app.training();
    let done = &training.read().cardio;
    rsx! {
        form { class: "fields", onsubmit: submit,
            label { class: "field",
                span { class: "over", {words.activity} }
                select { class: "tongue", onchange: move |event| activity.set(event.value().parse().unwrap_or(0)),
                    for (i, name) in words.activities.into_iter().enumerate() {
                        option { key: "{i}", value: "{i}", selected: activity() == i, {name} }
                    }
                }
            }
            div { class: "pair",
                label { class: "field",
                    span { class: "over", {words.how_long} }
                    input { inputmode: "numeric", autocomplete: "off", value: "{minutes}", oninput: move |event| minutes.set(event.value()) }
                }
                label { class: "field",
                    span { class: "over", {words.how_far} }
                    input { inputmode: "decimal", autocomplete: "off", value: "{distance}", oninput: move |event| distance.set(event.value()) }
                }
            }
            button { r#type: "submit", class: "act", disabled: read().is_none(), {words.save} }
        }
        if done.is_empty() {
            Empty {}
        }
        ul { class: "plain entries",
            for cardio in done.iter().rev().take(LISTED) {
                li { key: "{cardio.id}",
                    span { {summary(lang, cardio)} }
                    span { class: "mute", {short_date(lang, cardio.at)} }
                    Remove { record: cardio.id.clone() }
                }
            }
        }
    }
}

fn summary(lang: Lang, cardio: &Cardio) -> String {
    let words = lang.strings().history;
    let mut parts = vec![
        words.activities[cardio.activity as usize].to_owned(),
        fill(words.minutes, &[&cardio.minutes.to_string()]),
    ];
    if cardio.metres > 0 {
        parts.push(fill(words.km, &[&kilos(lang, cardio.metres)]));
    }
    parts.join(" · ")
}
