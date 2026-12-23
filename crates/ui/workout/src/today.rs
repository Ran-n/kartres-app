/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.267351
+ Revised: 	2026/12/23 07:49:44.267351
*/

//! Today: the day's trial, the cycle, and the first set with its gain on last time.

use crate::icons::Gear;
use crate::words::{day_name, exercise_name, last_time, load_reps};
use dioxus::prelude::*;
use kartres_i18n::{Lang, fill, kilos};
use kartres_training::{Target, time_off::comeback_percent};
use kartres_ui_shared::{App, Notches, Rule};
use kartres_workout::{Event, Training};

/// The screen the app opens on.
#[component]
pub fn Today(on_begin: EventHandler, on_settings: EventHandler) -> Element {
    let app = App::get();
    let (lang, words) = (app.lang(), app.strings());
    let training = app.training();
    let training = training.read();
    let open = training.live.as_ref();
    let day = open.map_or(training.next_day, |live| live.day);
    let begin = move |_| {
        kartres_ui_mascot::wake();
        if app.training().peek().live.is_none() {
            app.log(Event::Started { day });
        }
        on_begin.call(());
    };
    rsx! {
        main { class: "screen",
            div { class: "top",
                span { {date_line(lang)} }
                div { class: "side",
                    span { class: "plaque", {fill(words.level, &[&training.cycle.level.to_string()])} }
                    button { r#type: "button", class: "icon", aria_label: words.settings, onclick: move |_| on_settings.call(()), Gear {} }
                }
            }
            div {
                div { class: "over", {words.todays_trial} }
                h1 { {day_name(words, day)} }
            }
            div { class: "mute", {fill(words.cycle_step, &[&(training.cycle.step + 1).to_string()])} }
            Notches { done: training.cycle.step, length: training.cycle.length }
            Rule {}
            FirstUp { now: app.now() / 60 * 60 }
            div { class: "grow" }
            p { class: "mute centre",
                {format!("{} · {}", fill(words.about_minutes, &[&day.minutes().to_string()]), last_trained(lang, &training, app.now()))}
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
    let exercise = training
        .upcoming()
        .map_or(training.next_day.main_lift(), |up| up.exercise);
    let state = training.exercise(exercise);
    let target = training.target_at(exercise, now);
    let (load_g, reps) = training
        .upcoming()
        .map_or((target.load_g, target.reps), |up| (up.load_g, up.reps));
    let days = training.days_away(now).unwrap_or(0);
    rsx! {
        div { class: "panel",
            div { class: "over", {words.first_up} }
            strong { {exercise_name(words, exercise)} }
            div { class: "num", {load_reps(lang, load_g, reps)} }
            if comeback_percent(days) != Some(100) {
                div { class: "gain", {fill(words.comeback, &[&days.to_string()])} }
            } else {
                div { class: "gain", {change_line(lang, &target, state.last.map(|s| s.load_g))} }
            }
            if let Some(last) = &state.last {
                div { class: "mute", {last_time(lang, last)} }
            }
        }
    }
}

fn change_line(lang: Lang, target: &Target, last_g: Option<u32>) -> String {
    let words = lang.strings();
    match last_g {
        Some(last) if target.load_g > last => fill(words.more_than_last, &[&kilos(lang, target.load_g - last)]),
        Some(last) if target.load_g < last => fill(words.less_than_last, &[&kilos(lang, last - target.load_g)]),
        Some(_) => words.same_as_last.into(),
        None => words.finding.into(),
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
    match training.days_away(now) {
        None => words.never_trained.into(),
        Some(0) => words.trained_today.into(),
        Some(1) => words.trained_yesterday.into(),
        Some(days) => fill(words.trained_days_ago, &[&days.to_string()]),
    }
}
