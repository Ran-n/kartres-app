/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:27:04.968134
+ Revised: 	2026/12/23 16:27:04.968134
*/

//! How strong each exercise shows the person, over time.

use crate::Empty;
use crate::chart::{Chart, Point};
use dioxus::prelude::*;
use kartres_i18n::{Lang, fill, kilos};
use kartres_training::Kit;
use kartres_ui_shared::App;
use kartres_ui_shared::words::exercise_name;
use kartres_workout::{Exercise, Training};

#[component]
pub fn Strength() -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings());
    let training = app.training();
    let training = training.read();
    let trained = training.trained();
    let mut chosen = use_signal(|| None::<Exercise>);
    let Some(shown) = chosen().or_else(|| trained.first().copied()) else {
        return rsx! { Empty {} };
    };
    rsx! {
        Chart { key: "{shown:?}", name: exercise_name(words, &training, shown), points: points(lang, &training, shown) }
        div { class: "picks",
            for exercise in trained {
                button { key: "{exercise:?}", r#type: "button", aria_pressed: exercise == shown, onclick: move |_| chosen.set(Some(exercise)),
                    {exercise_name(words, &training, exercise)}
                }
            }
        }
    }
}

/// With a load, the estimate for one rep; with the body alone, the most reps in a set.
fn points(lang: Lang, training: &Training, exercise: Exercise) -> Vec<Point> {
    let words = lang.strings().history;
    if training.kit(exercise) == Kit::Body {
        let best = training.past.iter().filter_map(|session| {
            let reps = session.sets_of(exercise).iter().map(|s| s.reps).max()?;
            Some(Point {
                at: session.ended_at,
                value: f64::from(reps),
                text: fill(words.best_set, &[&reps.to_string()]),
            })
        });
        return best.collect();
    }
    let loads = training.strength(exercise).into_iter();
    // tenths of a kilo would claim more than an estimate knows
    let whole = |grams: u32| (grams + 500) / 1_000 * 1_000;
    loads
        .map(|(at, grams)| Point {
            at,
            value: f64::from(grams) / 1_000.0,
            text: fill(words.one_rep, &[&kilos(lang, whole(grams))]),
        })
        .collect()
}
