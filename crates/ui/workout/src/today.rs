/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.267351
+ Revised: 	2026/12/24 12:39:45.722653
*/

//! Today: the day's trial, the cycle, and the first set with its gain on last time.

use crate::icons::{Gear, Trace};
use dioxus::prelude::*;
use kartres_i18n::{Lang, count, fill, kilos};
use kartres_training::{SetRecord, time_off::comeback_percent};
use kartres_ui_shared::words::{day_name, exercise_name, last_time, load_reps};
use kartres_ui_shared::{App, Notches, Rule};
use kartres_workout::{Condition, DayPlan, Live, Training, Upcoming};
use std::cmp::Ordering;

/// The screen the app opens on, with the ways to the history and the settings.
#[component]
pub fn Today(on_begin: EventHandler<Condition>, history: EventHandler, settings: EventHandler) -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings());
    let training = app.training();
    let training = training.read();
    let mut rough = use_signal(|| false);
    let open = training.live();
    let day = open.map_or(training.next_day, |live| live.day);
    let minutes = open.map_or_else(|| training.next_plan().map_or(0, DayPlan::minutes), Live::minutes);
    let begin = move |_| {
        kartres_ui_mascot::wake();
        on_begin.call(rough().into());
    };
    rsx! {
        main { class: "screen",
            div { class: "top",
                span { {date_line(lang)} }
                div { class: "side",
                    span { class: "plaque", {fill(words.level, &[&training.cycle.level.to_string()])} }
                    button { r#type: "button", class: "icon", aria_label: words.history.title, onclick: move |_| history.call(()), Trace {} }
                    button { r#type: "button", class: "icon", aria_label: words.settings, onclick: move |_| settings.call(()), Gear {} }
                }
            }
            div {
                div { class: "over", {words.todays_trial} }
                h1 { {day_name(words, &training, day)} }
            }
            div { class: "mute", {fill(words.cycle_step, &[&(training.cycle.step + 1).to_string()])} }
            Notches { done: training.cycle.step, length: training.cycle.length }
            Rule {}
            FirstUp { now: app.now() / 60 * 60 }
            div { class: "grow" }
            p { class: "mute centre",
                {format!("{} · {}", fill(words.about_minutes, &[&minutes.to_string()]), last_trained(lang, &training, app.now()))}
            }
            if open.is_none() {
                div { class: "centre",
                    button { r#type: "button", class: "quiet check", role: "switch", aria_checked: rough(), onclick: move |_| rough.toggle(), {words.rough} }
                    if rough() {
                        p { class: "mute", {words.rough_hint} }
                    }
                }
            }
            button { r#type: "button", class: "act", onclick: begin,
                {if open.is_some() { words.resume } else { words.begin }}
            }
        }
    }
}

/// The first exercise of the day, or the set waiting in an open session.
#[component]
fn FirstUp(now: i64) -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings());
    let training = app.training();
    let training = training.read();
    let Some(next) = training.upcoming().or_else(|| training.opening(now)) else {
        return rsx! {};
    };
    let last = training.exercise(next.exercise).and_then(|state| state.last);
    let days = training.days_away(now).unwrap_or(0);
    rsx! {
        div { class: "panel",
            div { class: "over", {words.first_up} }
            strong { {exercise_name(words, &training, next.exercise)} }
            div { class: "num", {load_reps(lang, next.load_g, next.reps)} }
            if comeback_percent(days) != Some(100) {
                div { class: "gain", {fill(words.comeback, &[&days.to_string()])} }
            } else {
                div { class: "gain", {change_line(lang, &next, last.as_ref())} }
            }
            if let Some(last) = &last {
                div { class: "mute", {last_time(lang, last)} }
            }
        }
    }
}

fn change_line(lang: Lang, next: &Upcoming, last: Option<&SetRecord>) -> String {
    let words = lang.strings();
    let body = next.load_g == 0;
    let Some(last) = last else {
        return match (next.finding, body) {
            (true, true) => words.finding_reps.into(),
            (true, false) => words.finding.into(),
            // a weight the person gave: there is nothing to find or to compare
            (false, _) => String::new(),
        };
    };
    if body {
        let change = next.reps.abs_diff(last.reps);
        return match next.reps.cmp(&last.reps) {
            Ordering::Greater => count(words.more_reps_than_last, change, &[]),
            Ordering::Less => count(words.fewer_reps_than_last, change, &[]),
            Ordering::Equal => words.same_reps_as_last.into(),
        };
    }
    let change = kilos(lang, next.load_g.abs_diff(last.load_g));
    match next.load_g.cmp(&last.load_g) {
        Ordering::Greater => fill(words.more_than_last, &[&change]),
        Ordering::Less => fill(words.less_than_last, &[&change]),
        Ordering::Equal => words.same_as_last.into(),
    }
}

fn date_line(lang: Lang) -> String {
    let words = lang.strings();
    let (weekday, day, month) = kartres_clock::today();
    fill(
        words.date,
        &[words.weekdays[weekday], &day.to_string(), words.months[month - 1]],
    )
}

fn last_trained(lang: Lang, training: &Training, now: i64) -> String {
    let words = lang.strings();
    let days = training.last_at.map(|last| kartres_clock::days_between(last, now));
    match days {
        None => words.never_trained.into(),
        Some(0) => words.trained_today.into(),
        Some(1) => words.trained_yesterday.into(),
        Some(days) => fill(words.trained_days_ago, &[&days.to_string()]),
    }
}
