/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:11.583117
+ Revised: 	2026/12/23 15:32:11.583117
*/

//! The fields of the account's forms.

use dioxus::prelude::*;
use kartres_ui_shared::App;

/// A line of text with its name over it and a hint under it.
#[component]
pub fn Field(
    name: &'static str,
    value: Signal<String>,
    #[props(default)] hint: &'static str,
    #[props(default)] autocomplete: &'static str,
    #[props(default)] fixed: bool,
) -> Element {
    rsx! {
        label { class: "field",
            span { class: "over", {name} }
            input { r#type: "text", autocomplete, autocapitalize: "none", autocorrect: "off", spellcheck: "false", readonly: fixed, value: "{value}", oninput: move |event| value.set(event.value()) }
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
    value: Signal<String>,
    #[props(default)] hint: &'static str,
    autocomplete: &'static str,
) -> Element {
    let words = App::get().strings().accounts;
    let mut shown = use_signal(|| false);
    rsx! {
        div { class: "field",
            label {
                span { class: "over", {name} }
                input { r#type: if shown() { "text" } else { "password" }, autocomplete, autocapitalize: "none", spellcheck: "false", value: "{value}", oninput: move |event| value.set(event.value()) }
            }
            button { r#type: "button", class: "quiet", aria_pressed: shown(), onclick: move |_| shown.toggle(), {words.show} }
            if !hint.is_empty() {
                small { {hint} }
            }
        }
    }
}
