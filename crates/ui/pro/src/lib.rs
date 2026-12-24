/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:42:57.793501
+ Revised: 	2026/12/24 13:47:22.661324
*/

//! Pro mode: a routine of the person's own, written by hand or read from a coach's text. Everything is a draft until it
//! is saved, and the engine then trains it as it trains the app's own plans.

mod day;
mod draft;
mod make;
mod number;
mod paste;
mod pick;

use day::Day;
use dioxus::prelude::*;
use draft::Draft;
use kartres_i18n::fill;
use kartres_ui_shared::{App, Rule, use_heading, use_top};
use kartres_workout::Exercise;
use number::Number;

/// The part of the screen shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Routine,
    Paste,
    /// Choosing an exercise for the day at this place.
    Pick(usize),
    /// Making one for it.
    Make(usize),
}

/// Pro mode's screen.
#[component]
pub fn Pro(on_back: EventHandler, on_saved: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    let mut draft = use_signal(|| Draft::new(words, &app.training().peek()));
    let begun = use_hook(|| draft.peek().clone());
    let mut leaving = use_signal(|| false);
    let mut view = use_signal(|| View::Routine);
    use_top(view);
    use_heading(view);
    let mut read = use_signal(|| false);
    let back = move |_| match view() {
        View::Routine if leaving() || *draft.peek() == begun => on_back.call(()),
        View::Routine => leaving.set(true),
        View::Make(day) => view.set(View::Pick(day)),
        View::Paste | View::Pick(_) => view.set(View::Routine),
    };
    let mut add = move |(day, exercise): (usize, Exercise)| {
        draft.write().add(day, exercise, &app.training().peek());
        view.set(View::Routine);
    };
    let title = match view() {
        View::Routine => words.pro.title,
        View::Paste => words.pro.paste,
        View::Pick(_) => words.pro.add_exercise,
        View::Make(_) => words.pro.new_exercise,
    };
    rsx! {
        main { class: "screen",
            div { class: "top",
                button { r#type: "button", class: "quiet", "data-back": "", onclick: back, {words.back} }
            }
            if leaving() && view() == View::Routine {
                p { class: "wrong", role: "alert", {words.pro.leave_sure} }
            }
            h1 { {title} }
            Rule {}
            match view() {
                View::Routine => rsx! {
                    if read() {
                        p { class: "gain", role: "status", {words.pro.read_ok} }
                        if !draft.read().left_out.is_empty() {
                            p { class: "wrong", role: "alert", {fill(words.questions.left_out, &[&draft.read().left_out.join(", ")])} }
                        }
                    }
                    Routine { draft, on_view: move |next| view.set(next), on_saved }
                },
                View::Paste => rsx! {
                    paste::Paste { on_read: move |next| { draft.set(next); read.set(true); view.set(View::Routine) } }
                },
                View::Pick(day) => rsx! {
                    pick::Pick { draft, day, on_pick: move |exercise| add((day, exercise)), on_make: move |()| view.set(View::Make(day)) }
                },
                View::Make(day) => rsx! {
                    make::Make { on_made: move |craft: kartres_workout::Craft| { let exercise = Exercise::Own(craft.id); draft.write().crafts.push(craft); add((day, exercise)) } }
                },
            }
        }
    }
}

/// The routine: its days, its cycle and the button that saves it.
#[component]
fn Routine(draft: Signal<Draft>, on_view: EventHandler<View>, on_saved: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings().pro;
    let save = move |_| {
        draft.peek().save(app);
        on_saved.call(());
    };
    let shown = draft.read();
    rsx! {
        p { class: "mute", {words.hint} }
        button { r#type: "button", class: "act alt", onclick: move |_| on_view.call(View::Paste), {words.paste} }
        for (i, day) in shown.days.iter().enumerate() {
            Day { key: "{day.day:?}", draft, at: i, on_add: move |()| on_view.call(View::Pick(i)) }
        }
        button { r#type: "button", class: "act alt", disabled: shown.is_full(), onclick: move |_| draft.write().add_day(words.new_day), {words.add_day} }
        div { class: "fields",
            Number { name: words.cycle, value: shown.cycle, most: 200, empty: true, on_set: move |cycle| draft.write().cycle = cycle }
            small { class: "mute", {words.cycle_hint} }
        }
        button { r#type: "button", class: "act", disabled: !shown.ready(), onclick: save, {words.save} }
    }
}
