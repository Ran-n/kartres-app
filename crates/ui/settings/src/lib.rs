/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.012103
+ Revised: 	2026/12/24 12:39:36.841964
*/

//! Settings, saved as they are touched, and About: a list of lines, each its name and its value. Touching a line
//! unfolds its choices.

mod about;
mod looks;

use about::About;
use dioxus::prelude::*;
use kartres_i18n::Lang;
use kartres_ui_mascot::Figure;
use kartres_ui_shared::{App, Fold, MascotChoice, Rule, Theme};

/// The settings screen, with the ways to the screens its lines open.
#[component]
pub fn Settings(
    on_back: EventHandler,
    replan: EventHandler,
    account: EventHandler,
    subscription: EventHandler,
    pro: EventHandler,
) -> Element {
    let words = App::get().strings();
    rsx! {
        main { class: "screen",
            h1 { {words.settings} }
            Rule {}
            div { class: "menu",
                AccountLine { on_account: account }
                SubscriptionLine { on_open: subscription }
                PlanLine { on_replan: replan }
                ProLine { on_open: pro }
                MascotLine {}
                looks::Paid { on_locked: subscription }
                SoundLine {}
                ThemeLine {}
                LanguageLine {}
                kartres_ui_updates::UpdatesLine {}
            }
            div { class: "grow" }
            About {}
            div { class: "centre",
                button { r#type: "button", class: "quiet", "data-back": "", onclick: move |_| on_back.call(()), {words.back} }
            }
        }
    }
}

/// The account: touching it opens its own screen, or makes one.
#[component]
fn AccountLine(on_account: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings().accounts;
    let account = app.account();
    let account = account.read();
    let value = match account.as_ref() {
        None => words.none,
        Some(held) if held.token.is_none() => words.sign_in,
        Some(held) => &held.username,
    };
    rsx! {
        section {
            button { r#type: "button", class: "line", onclick: move |_| on_account.call(()),
                span { class: "name", {words.title} }
                span { class: "value", {value} }
            }
        }
    }
}

/// The subscription: touching it opens its own screen.
#[component]
fn SubscriptionLine(on_open: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings().shop;
    rsx! {
        section {
            button { r#type: "button", class: "line", onclick: move |_| on_open.call(()),
                span { class: "name", {words.title} }
                span { class: "value", {if app.subscribed() { app.strings().on } else { app.strings().off }} }
            }
        }
    }
}

/// The plan: touching it answers onboarding's questions again. A routine the person wrote would be lost, so they are asked
/// first.
#[component]
fn PlanLine(on_replan: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings().questions;
    let mut asked = use_signal(|| false);
    let press = move |_| {
        if asked() || !app.training().peek().plan.own {
            on_replan.call(());
        } else {
            asked.set(true);
        }
    };
    rsx! {
        section {
            button { r#type: "button", class: "line", onclick: press,
                span { class: "name", {words.plan} }
                span { class: "value", {words.replan} }
            }
            if asked() {
                p { class: "wrong said", role: "alert", {words.replan_sure} }
            }
        }
    }
}

/// Pro mode: touching it opens the routine, or says how to get it.
#[component]
fn ProLine(on_open: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    rsx! {
        section {
            button { r#type: "button", class: "line", onclick: move |_| on_open.call(()),
                span { class: "name", {words.pro.title} }
                span { class: "value", {if app.training().read().plan.own { words.on } else { "" }} }
            }
        }
    }
}

/// The mascots, drawn: always open, because they are the one setting worth seeing.
#[component]
fn MascotLine() -> Element {
    let app = App::get();
    let words = app.strings();
    let chosen = app.looks().mascot;
    rsx! {
        section { role: "group", aria_label: words.mascot,
            div { class: "line", span { class: "name", {words.mascot} } }
            div { class: "figures",
                for (mascot, label) in MascotChoice::FREE.into_iter().zip(words.mascots) {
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
        Fold { name: words.theme, value: words.themes[chosen as usize].to_owned(),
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
        Fold { name: app.strings().language, value: chosen.name().to_owned(),
            for lang in Lang::ALL {
                button { key: "{lang.code()}", r#type: "button", lang: lang.code(), aria_pressed: chosen == lang, onclick: move |_| app.set_prefs(|p| p.lang = Some(lang.code().into())), {lang.name()} }
            }
        }
    }
}
