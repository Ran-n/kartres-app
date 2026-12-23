/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:33:50.979063
+ Revised: 	2026/12/23 16:33:50.979063
*/

//! What the subscription opens for the mascot: eight more of them, its colour, and how it shows the level. Without a
//! subscription they can be seen, and touching one says how to get it.

use dioxus::prelude::*;
use kartres_ui_mascot::Figure;
use kartres_ui_shared::{Accent, App, Fold, LevelShown, MascotChoice, Prefs};

/// The lines of the paid looks. `on_locked` is called in place of a change when there is no subscription.
#[component]
pub fn Paid(on_locked: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings().shop;
    let looks = app.looks();
    let choose = move |change: fn(&mut Prefs, usize), i: usize| {
        if app.subscribed() {
            app.set_prefs(|p| change(p, i));
        } else {
            on_locked.call(());
        }
    };
    rsx! {
        section { role: "group", aria_label: words.with_it,
            div { class: "line", span { class: "name", {words.with_it} } }
            div { class: "figures many",
                for (i, (mascot, name)) in MascotChoice::PAID.into_iter().zip(words.mascots).enumerate() {
                    button { key: "{name}", r#type: "button", aria_pressed: looks.mascot == mascot, onclick: move |_| choose(|p, i| p.mascot = MascotChoice::PAID[i], i),
                        Figure { mascot }
                        {name}
                    }
                }
            }
        }
        Fold { name: words.accent, value: words.accents[looks.accent as usize].to_owned(),
            for (i, (accent, name)) in Accent::ALL.into_iter().zip(words.accents).enumerate() {
                button { key: "{name}", r#type: "button", class: "swatch", style: "--swatch:{accent.hex()}", aria_pressed: looks.accent == accent, onclick: move |_| choose(|p, i| p.accent = Accent::ALL[i], i), {name} }
            }
        }
        Fold { name: words.shown, value: words.showings[looks.level as usize].to_owned(),
            for (i, (level, name)) in LevelShown::ALL.into_iter().zip(words.showings).enumerate() {
                button { key: "{name}", r#type: "button", aria_pressed: looks.level == level, onclick: move |_| choose(|p, i| p.level = LevelShown::ALL[i], i), {name} }
            }
        }
        Fold { name: words.numerals, value: words.numeral_kinds[usize::from(looks.roman)].to_owned(),
            for (i, name) in words.numeral_kinds.into_iter().enumerate() {
                button { key: "{name}", r#type: "button", aria_pressed: usize::from(looks.roman) == i, onclick: move |_| choose(|p, i| p.roman = i == 1, i), {name} }
            }
        }
    }
}
