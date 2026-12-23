/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:43.518551
+ Revised: 	2026/12/23 15:31:25.191763
*/

//! Before the first set ever of an exercise: whether the person knows the weight they lift, and what it is.

use crate::quit::Quit;
use dioxus::prelude::*;
use kartres_i18n::{fill, kilos};
use kartres_ui_shared::words::exercise_name;
use kartres_ui_shared::{App, Rule};
use kartres_workout::Upcoming;

/// The heaviest load that is taken as meant, in grams.
const MOST_G: u32 = 500_000;

/// Asks, and answers with the load in grams, or with `None` to find it set by set.
#[component]
pub fn Usual(plan: Upcoming, on_answer: EventHandler<Option<u32>>, on_end: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    let mut knows = use_signal(|| false);
    if knows() {
        return rsx! {
            Weight { plan, on_load: move |load_g| on_answer.call(Some(load_g)), on_back: move |()| knows.set(false) }
        };
    }
    rsx! {
        main { class: "screen",
            div { class: "top", span { {exercise_name(words, &app.training().read(), plan.exercise)} } }
            h1 { {words.questions.know_weight} }
            Rule {}
            p { class: "mute", {fill(words.questions.know_hint, &[&plan.reps.to_string()])} }
            div { class: "grow" }
            button { r#type: "button", class: "act", onclick: move |_| on_answer.call(None), {words.questions.find_it} }
            button { r#type: "button", class: "act alt", onclick: move |_| knows.set(true), {words.questions.know_it} }
            Quit { on_end }
        }
    }
}

/// The weight: typed, or moved a step at a time.
#[component]
fn Weight(plan: Upcoming, on_load: EventHandler<u32>, on_back: EventHandler) -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings());
    let scheme = plan.scheme;
    let mut typed = use_signal(|| kilos(lang, plan.load_g));
    let load_g = grams(&typed());
    let mut step = move |up: bool| {
        let now = load_g.unwrap_or(plan.load_g);
        let next = if up {
            now + scheme.step_g()
        } else {
            now.saturating_sub(scheme.step_g())
        };
        typed.set(kilos(lang, scheme.round(next.min(MOST_G))));
    };
    rsx! {
        main { class: "screen",
            div { class: "top", span { {exercise_name(words, &app.training().read(), plan.exercise)} } }
            h1 { {words.questions.usual} }
            Rule {}
            div { class: "grow" }
            form { id: "usual", onsubmit: move |event| { event.prevent_default(); if let Some(load_g) = load_g { on_load.call(load_g) } },
                div { class: "stepper",
                    button { r#type: "button", aria_label: words.less_load, onclick: move |_| step(false), "−" }
                    label {
                        input { class: "num", inputmode: "decimal", autocomplete: "off", enterkeyhint: "done", size: "4", aria_label: words.questions.usual, value: "{typed}",
                            onfocus: move |_| { document::eval("document.activeElement?.select?.()"); },
                            oninput: move |event| typed.set(event.value()),
                        }
                        div { class: "unit", {words.kg} }
                    }
                    button { r#type: "button", aria_label: words.more_load, onclick: move |_| step(true), "+" }
                }
            }
            div { class: "grow" }
            button { r#type: "submit", form: "usual", class: "act", disabled: load_g.is_none(), {words.done} }
            button { r#type: "button", class: "act alt", "data-back": "", onclick: move |_| on_back.call(()), {words.back} }
        }
    }
}

/// The grams in a weight typed in kilos, with a comma or a point; `None` when it isn't one that can be lifted.
fn grams(typed: &str) -> Option<u32> {
    let kilos: f64 = typed.trim().replace(',', ".").parse().ok()?;
    let grams = (kilos * 1_000.0).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked to be between one gram and the most"
    )]
    (1.0..=f64::from(MOST_G)).contains(&grams).then_some(grams as u32)
}

#[cfg(test)]
mod tests {
    use super::grams;

    #[test]
    fn a_weight_is_read_as_people_type_it() {
        assert_eq!((grams("62.5"), grams(" 62,5 ")), (Some(62_500), Some(62_500)));
        let refused = ["", "0", "-5", "abc", "NaN", "inf", "1e9"];
        assert!(refused.iter().all(|text| grams(text).is_none()));
    }
}
