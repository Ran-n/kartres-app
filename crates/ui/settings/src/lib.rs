/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.012103
+ Revised: 	2026/12/23 13:36:51.626138
*/

//! Settings, saved as they are touched, and About: a list of lines, each its name and its value. Touching a line
//! unfolds its choices.

mod about;

use about::About;
use dioxus::prelude::*;
use kartres_i18n::Lang;
use kartres_ui_mascot::{Figure, Sound};
use kartres_ui_shared::{App, MascotChoice, Rule, Theme};

/// The settings screen.
#[component]
pub fn Settings(on_back: EventHandler, on_replan: EventHandler) -> Element {
    let words = App::get().strings();
    rsx! {
        main { class: "screen",
            h1 { {words.settings} }
            Rule {}
            div { class: "menu",
                PlanLine { on_replan }
                MascotLine {}
                SoundLine {}
                ThemeLine {}
                LanguageLine {}
            }
            div { class: "grow" }
            About {}
            div { class: "centre",
                button { r#type: "button", class: "quiet", "data-back": "", onclick: move |_| on_back.call(()), {words.back} }
            }
        }
    }
}

/// The plan: touching it answers onboarding's questions again.
#[component]
fn PlanLine(on_replan: EventHandler) -> Element {
    let words = App::get().strings().questions;
    rsx! {
        section {
            button { r#type: "button", class: "line", onclick: move |_| on_replan.call(()),
                span { class: "name", {words.plan} }
                span { class: "value", {words.replan} }
            }
        }
    }
}

/// The mascots, drawn: always open, because they are the one setting worth seeing.
#[component]
fn MascotLine() -> Element {
    let app = App::get();
    let words = app.strings();
    let chosen = app.prefs().read().mascot;
    rsx! {
        section { role: "group", aria_label: words.mascot,
            div { class: "line", span { class: "name", {words.mascot} } }
            div { class: "figures",
                for (mascot, label) in MascotChoice::ALL.into_iter().zip(words.mascots) {
                    button { key: "{label}", r#type: "button", aria_pressed: chosen == mascot, onclick: move |_| app.set_prefs(|p| p.mascot = mascot),
                        Figure { mascot }
                        {label}
                    }
                }
            }
        }
    }
}

/// Sound: one touch switches it.
#[component]
fn SoundLine() -> Element {
    let app = App::get();
    let words = app.strings();
    let on = app.prefs().read().sound;
    let switch = move |_| {
        app.set_prefs(|p| p.sound = !on);
        kartres_ui_mascot::sound(if on { Sound::Off } else { Sound::On });
    };
    rsx! {
        section {
            button { r#type: "button", class: "line", aria_pressed: on, onclick: switch,
                span { class: "name", {words.sound} }
                span { class: "value", {if on { words.on } else { words.off }} }
            }
        }
    }
}

#[component]
fn ThemeLine() -> Element {
    let app = App::get();
    let words = app.strings();
    let chosen = app.prefs().read().theme;
    rsx! {
        Fold { name: words.theme, value: words.themes[chosen as usize],
            for (theme, label) in Theme::ALL.into_iter().zip(words.themes) {
                button { key: "{label}", r#type: "button", aria_pressed: chosen == theme, onclick: move |_| app.set_prefs(|p| p.theme = theme), {label} }
            }
        }
    }
}

#[component]
fn LanguageLine() -> Element {
    let app = App::get();
    let chosen = app.lang();
    rsx! {
        Fold { name: app.strings().language, value: chosen.name(),
            for lang in Lang::ALL {
                button { key: "{lang.code()}", r#type: "button", lang: lang.code(), aria_pressed: chosen == lang, onclick: move |_| app.set_prefs(|p| p.lang = Some(lang.code().into())), {lang.name()} }
            }
        }
    }
}

/// A line that unfolds its choices.
#[component]
fn Fold(name: &'static str, value: &'static str, children: Element) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        section {
            button { r#type: "button", class: "line", aria_expanded: open(), onclick: move |_| open.toggle(),
                span { class: "name", {name} }
                span { class: "value", {value} }
            }
            if open() {
                div { class: "picks", {children} }
            }
        }
    }
}
