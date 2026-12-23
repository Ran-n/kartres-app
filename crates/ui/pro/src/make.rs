/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:42:57.874125
+ Revised: 	2026/12/23 16:42:57.874125
*/

//! Making an exercise of one's own.

use dioxus::prelude::*;
use kartres_storage::new_number;
use kartres_training::Kit;
use kartres_ui_shared::App;
use kartres_workout::{Area, Craft};

/// The kinds of load, as the texts list them.
const KITS: [Kit; 4] = [Kit::Barbell, Kit::Dumbbell, Kit::Machine, Kit::Body];

/// Its name, what it is loaded with and what it is hard on.
#[component]
pub fn Make(on_made: EventHandler<Craft>) -> Element {
    let words = App::get().strings();
    let mut name = use_signal(String::new);
    let mut kit = use_signal(|| 0_usize);
    let mut strains = use_signal(Vec::<Area>::new);
    let mut toggle = move |area: Area| {
        let mut strains = strains.write();
        match strains.iter().position(|a| *a == area) {
            Some(at) => drop(strains.remove(at)),
            None => strains.push(area),
        }
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_made.call(Craft {
            id: new_number(),
            name: name.peek().trim().into(),
            kit: KITS[kit()],
            strains: strains.peek().clone(),
        });
    };
    rsx! {
        form { class: "fields", onsubmit: submit,
            label { class: "field",
                span { class: "over", {words.pro.exercise_name} }
                input { autocomplete: "off", maxlength: 60, value: "{name}", oninput: move |event| name.set(event.value()) }
            }
            div { role: "group", aria_label: words.pro.kit,
                div { class: "over", {words.pro.kit} }
                div { class: "picks",
                    for (i, label) in words.pro.kits.into_iter().enumerate() {
                        button { key: "{label}", r#type: "button", aria_pressed: kit() == i, onclick: move |_| kit.set(i), {label} }
                    }
                }
            }
            div { role: "group", aria_label: words.pro.strains,
                div { class: "over", {words.pro.strains} }
                div { class: "picks",
                    for (area, label) in Area::ALL.into_iter().zip(words.questions.areas) {
                        button { key: "{label}", r#type: "button", aria_pressed: strains.read().contains(&area), onclick: move |_| toggle(area), {label} }
                    }
                }
            }
            button { r#type: "submit", class: "act", disabled: name.read().trim().is_empty(), {words.pro.add_exercise} }
        }
    }
}
