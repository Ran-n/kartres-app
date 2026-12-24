/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:27:04.639217
+ Revised: 	2026/12/24 13:47:21.793148
*/

//! What was done, in a carved list: sessions, strength, levels, body weight and cardio. Touching a line opens it.

mod cardio;
mod chart;
mod levels;
mod remove;
mod sessions;
mod strength;
mod weight;

use dioxus::prelude::*;
use kartres_i18n::{fill, kilos};
use kartres_ui_shared::{App, Rule, use_heading, use_top};

/// What is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    Sessions,
    Strength,
    Levels,
    Weight,
    Cardio,
}

/// The history, or at once its levels when the person comes back from watching one. `on_play` shows the end of the session
/// with that id again.
#[component]
pub fn History(#[props(default)] at_levels: bool, on_back: EventHandler, on_play: EventHandler<String>) -> Element {
    let app = App::get();
    let words = app.strings();
    let mut view = use_signal(|| at_levels.then_some(View::Levels));
    use_top(view);
    use_heading(view);
    let title = match view() {
        None => words.history.title,
        Some(View::Sessions) => words.history.sessions,
        Some(View::Strength) => words.history.strength,
        Some(View::Levels) => words.history.levels,
        Some(View::Weight) => words.history.weight,
        Some(View::Cardio) => words.history.cardio,
    };
    let back = move |_| match view() {
        Some(_) => view.set(None),
        None => on_back.call(()),
    };
    rsx! {
        main { class: "screen",
            // over the lists, which can be long
            div { class: "top",
                button { r#type: "button", class: "quiet", "data-back": "", onclick: back, {words.back} }
            }
            h1 { {title} }
            Rule {}
            match view() {
                None => rsx! { Lines { on_open: move |next| view.set(Some(next)) } },
                Some(View::Sessions) => rsx! { sessions::Sessions {} },
                Some(View::Strength) => rsx! { strength::Strength {} },
                Some(View::Levels) => rsx! { levels::Levels { on_play } },
                Some(View::Weight) => rsx! { weight::BodyWeight {} },
                Some(View::Cardio) => rsx! { cardio::CardioLog {} },
            }
        }
    }
}

/// A line for each kind, with where it stands.
#[component]
fn Lines(on_open: EventHandler<View>) -> Element {
    let app = App::get();
    let words = app.strings().history;
    let training = app.training();
    let training = training.read();
    let weight = training.weights.last();
    let lines = [
        (View::Sessions, words.sessions, training.sessions.to_string()),
        (View::Strength, words.strength, String::new()),
        (
            View::Levels,
            words.levels,
            fill(app.strings().level, &[&training.cycle.level.to_string()]),
        ),
        (
            View::Weight,
            words.weight,
            weight.map_or_else(String::new, |w| format!("{} kg", kilos(app.lang(), w.grams))),
        ),
        (View::Cardio, words.cardio, training.cardio.len().to_string()),
    ];
    rsx! {
        div { class: "menu",
            for (view, name, value) in lines {
                section { key: "{name}",
                    button { r#type: "button", class: "line", onclick: move |_| on_open.call(view),
                        span { class: "name", {name} }
                        span { class: "value", {value} }
                    }
                }
            }
        }
    }
}

/// When nothing was done yet.
#[component]
fn Empty() -> Element {
    rsx! { p { class: "mute", {App::get().strings().history.empty} } }
}
