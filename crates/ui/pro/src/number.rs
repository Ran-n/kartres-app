/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:42:57.952720
+ Revised: 	2026/12/23 22:26:54.549888
*/

//! A number to type.

use dioxus::prelude::*;
use kartres_ui_shared::{TextLine, use_typed};

/// A whole number from 1 to `most`, or from 1 only when it may not be `empty`. It is taken when the person leaves the
/// field; anything else puts back what was there.
#[component]
pub fn Number(
    name: String,
    value: Option<u32>,
    most: u32,
    #[props(default)] empty: bool,
    on_set: EventHandler<Option<u32>>,
) -> Element {
    let text = move |value: Option<u32>| value.map_or_else(String::new, |n| n.to_string());
    let typed = use_typed(|| text(value));
    let leave = move |()| {
        let given = typed
            .peek()
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=most).contains(n));
        let taken = if given.is_some() || (empty && typed.peek().trim().is_empty()) {
            given
        } else {
            value
        };
        typed.replace(text(taken));
        if taken != value {
            on_set.call(taken);
        }
    };
    rsx! {
        label { class: "field",
            span { class: "over", {name} }
            TextLine { typed, on_leave: leave, inputmode: "numeric" }
        }
    }
}
