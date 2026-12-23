/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.890818
+ Revised: 	2026/12/23 15:31:23.658765
*/

//! The set: its load and reps are the centre; the clock runs small in the corner.

use crate::icons::ClockFace;
use crate::quit::Quit;
use crate::session::{Draft, seconds};
use dioxus::prelude::*;
use kartres_i18n::{clock, fill, kilos};
use kartres_training::Kit;
use kartres_ui_shared::words::{exercise_name, last_time};
use kartres_ui_shared::{App, Rule, Step, Stepper};

/// The set to do.
#[component]
pub fn Lift(
    draft: Draft,
    on_change: EventHandler<Draft>,
    on_all: EventHandler,
    on_fewer: EventHandler,
    on_end: EventHandler,
) -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings());
    let last = app
        .training()
        .read()
        .exercise(draft.plan.exercise)
        .and_then(|state| state.last);
    rsx! {
        main { class: "screen",
            div { class: "top",
                span { {exercise_name(words, &app.training().read(), draft.plan.exercise)} }
                span { class: "clock", ClockFace {} {clock(seconds(draft.from, app.now()))} }
            }
            SetHead { number: draft.plan.number }
            Rule {}
            div { class: "grow" }
            Loads { draft, on_change }
            div { class: "grow" }
            if let Some(last) = &last {
                p { class: "mute centre", {last_time(lang, last)} }
            }
            button { r#type: "button", class: "act", onclick: move |_| on_all.call(()), {fill(words.all_done, &[&draft.reps.to_string()])} }
            button { r#type: "button", class: "act alt", onclick: move |_| on_fewer.call(()), {words.fewer} }
            Quit { on_end }
        }
    }
}

/// "Set 2", with a dot for each set done and one for this.
#[component]
fn SetHead(number: usize) -> Element {
    let words = App::get().strings();
    rsx! {
        div { class: "head",
            h1 { {fill(words.set_number, &[&number.to_string()])} }
            div { class: "dots", role: "img", aria_label: fill(words.sets_done, &[&(number - 1).to_string()]),
                for i in 1..number { i { key: "{i}" } }
                i { class: "now" }
            }
        }
    }
}

/// The two steppers; the body alone has no load to set.
#[component]
fn Loads(draft: Draft, on_change: EventHandler<Draft>) -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings());
    let step_g = draft.plan.scheme.step_g();
    let load = move |step| {
        let load_g = match step {
            Step::Down => draft.load_g.saturating_sub(step_g).max(step_g),
            Step::Up => draft.load_g + step_g,
        };
        on_change.call(Draft { load_g, ..draft });
    };
    let reps = move |step| {
        on_change.call(Draft {
            reps: stepped(draft.reps, step).max(1),
            ..draft
        });
    };
    rsx! {
        if draft.plan.scheme.kit != Kit::Body {
            Stepper { value: kilos(lang, draft.load_g), unit: words.kg, labels: (words.less_load, words.more_load), on_step: load }
        }
        Stepper { value: draft.reps.to_string(), unit: words.reps, labels: (words.fewer_reps, words.more_reps), on_step: reps }
    }
}

fn stepped(reps: u32, step: Step) -> u32 {
    match step {
        Step::Down => reps.saturating_sub(1),
        Step::Up => (reps + 1).min(100),
    }
}

/// How many reps were managed, when not all.
#[component]
pub fn Fewer(most: u32, on_reps: EventHandler<u32>, on_back: EventHandler) -> Element {
    let words = App::get().strings();
    let mut reps = use_signal(|| most);
    rsx! {
        main { class: "screen",
            div { class: "top" }
            h1 { {words.how_many} }
            Rule {}
            div { class: "grow" }
            Stepper { value: reps().to_string(), unit: words.reps, labels: (words.fewer_reps, words.more_reps), on_step: move |step| reps.set(stepped(reps(), step).min(most)) }
            div { class: "grow" }
            button { r#type: "button", class: "act", onclick: move |_| on_reps.call(reps()), {words.done} }
            button { r#type: "button", class: "act alt", "data-back": "", onclick: move |_| on_back.call(()), {words.back} }
        }
    }
}
