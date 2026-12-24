/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:42:57.630327
+ Revised: 	2026/12/24 12:39:32.153618
*/

//! A day of the routine: its name, and its exercises with their numbers.

use crate::draft::Draft;
use crate::number::Number;
use dioxus::prelude::*;
use kartres_i18n::{grams, kilos};
use kartres_training::{Kit, Scheme};
use kartres_ui_shared::{App, TextLine, use_typed};
use std::cmp::Ordering;

/// The day at `at`.
#[component]
pub fn Day(draft: Signal<Draft>, at: usize, on_add: EventHandler) -> Element {
    let words = App::get().strings().pro;
    let name = use_typed(|| {
        draft
            .peek()
            .days
            .get(at)
            .and_then(|day| day.name.clone())
            .unwrap_or_default()
    });
    let shown = draft.read();
    let Some(day) = shown.days.get(at) else {
        return rsx! {};
    };
    rsx! {
        section { class: "panel day",
            label { class: "field",
                span { class: "over", {words.day_name} }
                TextLine { typed: name, on_type: move |name| draft.write().days[at].name = Some(name), maxlength: 40 }
            }
            for (i, lift) in day.lifts.iter().enumerate() {
                LiftLine { key: "{lift.exercise:?}", draft, day: at, at: i }
            }
            button { r#type: "button", class: "act alt", onclick: move |_| on_add.call(()), {words.add_exercise} }
            RemoveDay { is_empty: day.lifts.is_empty(), on_remove: move |()| { draft.write().days.remove(at); } }
        }
    }
}

/// Removes the day: at once when it holds nothing, else when touched again.
#[component]
fn RemoveDay(is_empty: bool, on_remove: EventHandler) -> Element {
    let words = App::get().strings();
    let mut asked = use_signal(|| false);
    let press = move |_| {
        if is_empty || asked() {
            on_remove.call(());
        } else {
            asked.set(true);
        }
    };
    rsx! {
        button { r#type: "button", class: "quiet", aria_live: "polite", onclick: press, {if asked() { words.history.remove_sure } else { words.pro.remove_day }} }
    }
}

/// An exercise: its sets and reps, and all its numbers once it is touched.
#[component]
fn LiftLine(draft: Signal<Draft>, day: usize, at: usize) -> Element {
    let app = App::get();
    let words = app.strings();
    let mut open = use_signal(|| false);
    let training = app.training();
    let shown = draft.read();
    let Some(lift) = shown.days.get(day).and_then(|d| d.lifts.get(at)).copied() else {
        return rsx! {};
    };
    let Scheme {
        sets,
        reps: (low, high),
        ..
    } = lift.scheme;
    let reps = match low.cmp(&high) {
        Ordering::Equal => low.to_string(),
        Ordering::Less => format!("{low}–{high}"),
        // half way through typing a new range; saving puts it the right way round
        Ordering::Greater => format!("{high}–{low}"),
    };
    rsx! {
        div { class: "lift",
            button { r#type: "button", class: "line", aria_expanded: open(), onclick: move |_| open.toggle(),
                span { class: "name", {shown.name(words, &training.read(), lift.exercise)} }
                span { class: "value", "{sets} × {reps}" }
            }
            if open() {
                Numbers { scheme: lift.scheme, on_change: move |scheme| draft.write().days[day].lifts[at].scheme = scheme }
                div { class: "pair",
                    if at > 0 {
                        button { r#type: "button", class: "quiet", onclick: move |_| draft.write().days[day].lifts.swap(at, at - 1), {words.pro.up} }
                    }
                    button { r#type: "button", class: "quiet", onclick: move |_| { draft.write().days[day].lifts.remove(at); }, {words.history.remove} }
                }
            }
        }
    }
}

/// Every number of an exercise.
#[component]
fn Numbers(scheme: Scheme, on_change: EventHandler<Scheme>) -> Element {
    let words = App::get().strings().pro;
    let rules = scheme.rules;
    let set = move |change: &dyn Fn(&mut Scheme)| {
        let mut next = scheme;
        change(&mut next);
        on_change.call(next);
    };
    let sets = u32::try_from(scheme.sets).unwrap_or(1);
    rsx! {
        div { class: "numbers",
            Number { name: words.sets, value: sets, most: 12, on_set: move |n: Option<u32>| set(&|s| s.sets = n.unwrap_or(sets) as usize) }
            Number { name: words.rest, value: scheme.rest_s, most: 900, on_set: move |n: Option<u32>| set(&|s| s.rest_s = n.unwrap_or(s.rest_s)) }
            Number { name: words.from, value: scheme.reps.0, most: 100, on_set: move |n: Option<u32>| set(&|s| s.reps.0 = n.unwrap_or(s.reps.0)) }
            Number { name: words.to, value: scheme.reps.1, most: 100, on_set: move |n: Option<u32>| set(&|s| s.reps.1 = n.unwrap_or(s.reps.1)) }
            Number { name: words.tops, value: rules.tops, most: 20, on_set: move |n: Option<u32>| set(&|s| s.rules.tops = n.unwrap_or(s.rules.tops)) }
            Number { name: words.fails, value: rules.fails, most: 20, on_set: move |n: Option<u32>| set(&|s| s.rules.fails = n.unwrap_or(s.rules.fails)) }
            if scheme.kit != Kit::Body {
                StepField { step_g: scheme.step_g(), on_set: move |step_g| set(&|s| s.rules.step_g = Some(step_g).filter(|&g| g != s.kit.step_g())) }
            }
        }
    }
}

/// How much load is added at a time, in kilos.
#[component]
fn StepField(step_g: u32, on_set: EventHandler<u32>) -> Element {
    let app = App::get();
    let lang = app.lang();
    let typed = use_typed(|| kilos(lang, step_g));
    let leave = move |()| {
        let given = grams(&typed.peek()).filter(|&g| g >= 100);
        match given {
            Some(given) if given != step_g => on_set.call(given),
            Some(_) => {}
            None => typed.replace(kilos(lang, step_g)),
        }
    };
    rsx! {
        label { class: "field",
            span { class: "over", {app.strings().pro.step} }
            TextLine { typed, on_leave: leave, inputmode: "decimal" }
        }
    }
}
