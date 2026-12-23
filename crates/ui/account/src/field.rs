/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:11.583117
+ Revised: 	2026/12/23 22:26:54.106071
*/

//! The fields of the account's forms.

use dioxus::prelude::*;
use kartres_ui_shared::{App, TextLine, Typed};

/// A line of text with its name over it and a hint under it.
#[component]
pub fn Field(
    name: &'static str,
    value: Typed,
    #[props(default)] hint: &'static str,
    #[props(default)] autocomplete: &'static str,
    #[props(default)] fixed: bool,
) -> Element {
    rsx! {
        label { class: "field",
            span { class: "over", {name} }
            TextLine { typed: value, autocomplete, verbatim: true, readonly: fixed }
            if !hint.is_empty() {
                small { {hint} }
            }
        }
    }
}

/// A password, hidden until the person asks to see it.
#[component]
pub fn Secret(
    name: &'static str,
    value: Typed,
    #[props(default)] hint: &'static str,
    autocomplete: &'static str,
) -> Element {
    let words = App::get().strings().accounts;
    let mut shown = use_signal(|| false);
    let kind = if shown() { "text" } else { "password" };
    rsx! {
        div { class: "field",
            label {
                span { class: "over", {name} }
                TextLine { typed: value, kind, autocomplete, verbatim: true }
            }
            button { r#type: "button", class: "quiet", aria_pressed: shown(), onclick: move |_| shown.toggle(), {words.show} }
            if !hint.is_empty() {
                small { {hint} }
            }
        }
    }
}
