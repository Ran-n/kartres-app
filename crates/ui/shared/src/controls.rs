/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.275147
+ Revised: 	2026/12/24 13:47:23.144248
*/

//! The controls more than one screen uses.

use crate::App;
use dioxus::prelude::*;
use kartres_i18n::Lang;

/// Shows a screen from its top again whenever `view`, the part of it shown, changes: the same page stays, scrolled where
/// the last part left it.
pub fn use_top<T: PartialEq + 'static>(view: Signal<T>) {
    use_effect(move || {
        view.read();
        document::eval("document.querySelector('.screen')?.scrollTo(0, 0);");
    });
}

/// Moves the focus to the heading of each new part of a screen, or of each new screen, so a screen reader says it and the
/// keyboard goes on from there. The first is left alone.
pub fn use_heading<T: PartialEq + 'static>(view: impl Into<ReadSignal<T>>) {
    let view = view.into();
    let mut is_first = use_hook(|| CopyValue::new(true));
    use_effect(move || {
        view.read();
        if !is_first.replace(false) {
            document::eval(
                "requestAnimationFrame(() => {
                   const heading = document.querySelector('.screen h1');
                   if (heading) { heading.tabIndex = -1; heading.focus({ preventScroll: true }); }
                 });",
            );
        }
    });
}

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

/// A line that unfolds its choices.
#[component]
pub fn Fold(name: &'static str, value: String, children: Element) -> Element {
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

/// The language, for the first screens: the system's may not be the person's.
#[component]
pub fn Language() -> Element {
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
