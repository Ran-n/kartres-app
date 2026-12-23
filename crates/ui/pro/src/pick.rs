/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:42:58.134173
+ Revised: 	2026/12/23 16:42:58.134173
*/

//! Choosing an exercise for a day: the person's own first, then the app's by name.

use crate::draft::Draft;
use dioxus::prelude::*;
use kartres_ui_shared::App;
use kartres_workout::{Exercise, plain_name};

/// The exercises the day at `day` doesn't have yet.
#[component]
pub fn Pick(draft: Signal<Draft>, day: usize, on_pick: EventHandler<Exercise>, on_make: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    let training = app.training();
    let training = training.read();
    let draft = draft.read();
    let there: Vec<Exercise> = draft
        .days
        .get(day)
        .into_iter()
        .flat_map(|d| d.lifts.iter().map(|l| l.exercise))
        .collect();
    let mut own: Vec<u64> = training.crafts.keys().copied().collect();
    own.extend(
        draft
            .crafts
            .iter()
            .map(|craft| craft.id)
            .filter(|id| !training.crafts.contains_key(id)),
    );
    let named = |exercise: Exercise| (draft.name(words, &training, exercise), exercise);
    let mut own: Vec<_> = own.into_iter().map(|id| named(Exercise::Own(id))).collect();
    let mut known: Vec<_> = Exercise::ALL.iter().map(|&exercise| named(exercise)).collect();
    own.sort_by_key(|(name, _)| plain_name(name));
    known.sort_by_key(|(name, _)| plain_name(name));
    let offered = own
        .into_iter()
        .chain(known)
        .filter(|(_, exercise)| !there.contains(exercise));
    rsx! {
        button { r#type: "button", class: "act alt", onclick: move |_| on_make.call(()), {words.pro.new_exercise} }
        div { class: "picks",
            for (name, exercise) in offered {
                button { key: "{exercise:?}", r#type: "button", onclick: move |_| on_pick.call(exercise), {name} }
            }
        }
    }
}
