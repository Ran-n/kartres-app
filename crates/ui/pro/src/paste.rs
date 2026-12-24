/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:42:58.041540
+ Revised: 	2026/12/24 13:47:22.707478
*/

//! Pasting a coach's plan.

use crate::draft::Draft;
use dioxus::prelude::*;
use kartres_ui_shared::App;
use kartres_workout::{Exercise, read_plan};

/// The text, and what reading it gives.
#[component]
pub fn Paste(on_read: EventHandler<Draft>) -> Element {
    let app = App::get();
    let words = app.strings();
    let mut text = use_signal(String::new);
    let mut unread = use_signal(|| false);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let draft = Draft::read(read_plan(&text.peek()), words.pro.new_day, &app.training().peek());
        if draft.ready() {
            on_read.call(draft);
        } else {
            unread.set(true);
        }
    };
    let name = |exercise: Exercise| exercise.index().map_or("", |i| words.exercises[i]);
    let example = format!(
        "{}\n{} 4x8-10 90 s\n{} 3x12 60 kg",
        words.days[0],
        name(Exercise::BenchPress),
        name(Exercise::TricepsPushdown)
    );
    rsx! {
        p { class: "mute", {words.pro.paste_hint} }
        pre { class: "example", {example} }
        form { class: "fields", onsubmit: submit,
            label { class: "field",
                span { class: "spoken", {words.pro.paste} }
                // without a value: the page holds what is typed (see TextLine)
                textarea { rows: 10, oninput: move |event| { text.set(event.value()); unread.set(false); } }
            }
            if unread() {
                p { class: "wrong", role: "alert", {words.pro.unread} }
            }
            button { r#type: "submit", class: "act", disabled: text.read().trim().is_empty(), {words.pro.read} }
        }
    }
}
