/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:43.049177
+ Revised: 	2026/12/23 13:36:51.533389
*/

//! The questions, one a screen. A tap answers and moves on; only the parts that hurt take several taps.

use dioxus::prelude::*;
use kartres_i18n::{Lang, fill};
use kartres_ui_mascot::Figure;
use kartres_ui_shared::{App, MascotChoice, Notches, Rule};
use kartres_workout::{Area, Equipment, Experience, Goal, Profile};

/// The questions, in order.
const STEPS: u32 = 6;

/// Asks everything and answers with the profile. `on_back`, when there is somewhere to go back to, leaves without
/// changing anything.
#[component]
pub fn Onboarding(on_done: EventHandler<Profile>, on_back: Option<EventHandler>) -> Element {
    let app = App::get();
    let mut step = use_signal(|| 0_u32);
    let mut answers = use_signal(|| app.training().peek().profile.clone());
    let mut change = move |set: &dyn Fn(&mut Profile)| {
        set(answers.write().get_or_insert_with(untouched));
        step += 1;
    };
    // an answer shows as chosen only once it was given: here, or in the plan being made again
    let given = answers();
    let words = app.strings().questions;
    let mut reached = use_signal(|| if given.is_some() { STEPS } else { 0 });
    if step() > reached() {
        reached.set(step());
    }
    let given = given.filter(|_| step() < reached());
    let back = move |_| match (step(), on_back) {
        (0, Some(leave)) => leave.call(()),
        _ => step.set(step().saturating_sub(1)),
    };
    rsx! {
        main { class: "screen",
            div { class: "top",
                if step() > 0 || on_back.is_some() {
                    button { r#type: "button", class: "quiet", "data-back": "", onclick: back, {app.strings().back} }
                } else {
                    span {}
                    Language {}
                }
            }
            Notches { done: step(), length: STEPS }
            match step() {
                0 => rsx! {
                    Choices { title: words.goal, options: texts(&words.goals), chosen: given.map(|p| p.goal as usize), on_choose: move |i: usize| change(&|p| p.goal = Goal::ALL[i]) }
                },
                1 => rsx! {
                    Choices { title: words.days, options: weeks(words.days_a_week), chosen: given.map(|p| usize::from(p.days - Profile::DAYS.start())),
                        on_choose: move |i: usize| change(&|p| p.days = Profile::DAYS.clone().nth(i).unwrap_or(p.days)) }
                },
                2 => rsx! {
                    Choices { title: words.experience, options: texts(&words.experiences), chosen: given.map(|p| p.experience as usize), on_choose: move |i: usize| change(&|p| p.experience = Experience::ALL[i]) }
                },
                3 => rsx! {
                    Choices { title: words.equipment, options: texts(&words.equipments), chosen: given.map(|p| p.equipment as usize), on_choose: move |i: usize| change(&|p| p.equipment = Equipment::ALL[i]) }
                },
                4 => rsx! {
                    Sore { before: answers().map(|p| p.sore).unwrap_or_default(), on_answer: move |sore: Vec<Area>| change(&|p| p.sore.clone_from(&sore)) }
                },
                _ => rsx! {
                    Companion { on_choose: move |()| on_done.call(answers().unwrap_or_else(untouched)) }
                },
            }
        }
    }
}

/// The answers before any is given.
fn untouched() -> Profile {
    Profile {
        goal: Goal::Muscle,
        days: 3,
        experience: Experience::New,
        equipment: Equipment::Gym,
        sore: Vec::new(),
    }
}

fn texts(options: &[&str]) -> Vec<String> {
    options.iter().map(ToString::to_string).collect()
}

fn weeks(text: &str) -> Vec<String> {
    Profile::DAYS.map(|days| fill(text, &[&days.to_string()])).collect()
}

/// A question with one answer.
#[component]
fn Choices(title: String, options: Vec<String>, chosen: Option<usize>, on_choose: EventHandler<usize>) -> Element {
    rsx! {
        h1 { {title} }
        Rule {}
        div { class: "grow" }
        div { class: "feels",
            for (i, option) in options.into_iter().enumerate() {
                button { key: "{option}", r#type: "button", aria_pressed: chosen == Some(i), onclick: move |_| on_choose.call(i), {option} }
            }
        }
        div { class: "grow" }
    }
}

/// Where it hurts: any number of parts, or none.
#[component]
fn Sore(before: Vec<Area>, on_answer: EventHandler<Vec<Area>>) -> Element {
    let words = App::get().strings();
    let mut sore = use_signal(|| before);
    let mut toggle = move |area: Area| {
        let mut sore = sore.write();
        match sore.iter().position(|a| *a == area) {
            Some(at) => drop(sore.remove(at)),
            None => sore.push(area),
        }
    };
    rsx! {
        h1 { {words.questions.sore} }
        Rule {}
        p { class: "mute", {words.questions.sore_hint} }
        div { class: "grow" }
        div { class: "feels",
            for (area, name) in Area::ALL.into_iter().zip(words.questions.areas) {
                button { key: "{name}", r#type: "button", aria_pressed: sore.read().contains(&area), onclick: move |_| toggle(area), {name} }
            }
        }
        div { class: "grow" }
        button { r#type: "button", class: "act", onclick: move |_| on_answer.call(sore()),
            {if sore.read().is_empty() { words.questions.none_sore } else { words.done }}
        }
    }
}

/// The last question: the mascot. The tap also lets it sound.
#[component]
fn Companion(on_choose: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    let choose = move |mascot| {
        kartres_ui_mascot::wake();
        app.set_prefs(|p| p.mascot = mascot);
        on_choose.call(());
    };
    rsx! {
        h1 { {words.questions.mascot} }
        Rule {}
        div { class: "grow" }
        div { class: "figures",
            for (mascot, name) in MascotChoice::ALL.into_iter().zip(words.mascots) {
                button { key: "{name}", r#type: "button", onclick: move |_| choose(mascot), Figure { mascot } {name} }
            }
        }
        div { class: "grow" }
    }
}

/// The language, on the first screen: the system's may not be the person's.
#[component]
fn Language() -> Element {
    let app = App::get();
    let choose = move |event: FormEvent| app.set_prefs(|p| p.lang = Some(event.value()));
    rsx! {
        select { class: "tongue", aria_label: app.strings().language, onchange: choose,
            for lang in Lang::ALL {
                option { key: "{lang.code()}", value: lang.code(), selected: app.lang() == lang, {lang.name()} }
            }
        }
    }
}
