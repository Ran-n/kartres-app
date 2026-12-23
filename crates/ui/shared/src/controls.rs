/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.275147
+ Revised: 	2026/12/23 07:49:43.275147
*/

//! The controls more than one screen uses.

use dioxus::prelude::*;

/// The bronze rule under a heading.
#[component]
pub fn Rule() -> Element {
    rsx! { div { class: "rule", aria_hidden: true } }
}

/// A big value between − and +.
#[component]
pub fn Stepper(
    value: String,
    unit: String,
    labels: (&'static str, &'static str),
    on_step: EventHandler<Step>,
) -> Element {
    rsx! {
        div { class: "stepper",
            button { r#type: "button", aria_label: labels.0, onclick: move |_| on_step.call(Step::Down), "−" }
            div { aria_live: "polite",
                div { class: "num", {value} }
                div { class: "unit", {unit} }
            }
            button { r#type: "button", aria_label: labels.1, onclick: move |_| on_step.call(Step::Up), "+" }
        }
    }
}

/// Which way a [`Stepper`] was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The minus.
    Down,
    /// The plus.
    Up,
}

/// The cycle's steps in a row: the ones won, the one at stake, the ones to come.
#[component]
pub fn Notches(done: u32, length: u32) -> Element {
    rsx! {
        div { class: "notches", aria_hidden: true,
            for i in 0..length {
                i { key: "{i}", class: if i < done { "won" } else if i == done { "now" } }
            }
        }
    }
}
