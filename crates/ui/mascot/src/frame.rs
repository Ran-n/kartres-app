/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:42.818461
+ Revised: 	2026/12/23 07:49:42.818461
*/

//! The frame the mascot lives in.

use dioxus::prelude::*;
use kartres_training::Cycle;
use kartres_ui_shared::{App, MascotChoice, Prefs, font_faces};
use serde_json::json;

const SCRIPT: &str = include_str!("../assets/mascot.js");
const STYLE: &str = include_str!("../assets/mascot.css");
/// The accent of the demo's figures.
const ACCENT: &str = "#e0443c";

/// The mascot's frame. It stays mounted for the app's whole life; `away` moves it out of sight. A new figure or
/// language builds it again.
#[component]
pub fn Mascot(away: bool) -> Element {
    let app = App::get();
    let page = use_memo(move || {
        let prefs = app.prefs().read().clone();
        page(&prefs, app.training().peek().cycle)
    });
    // the frame keeps the page it was built with: the sound switch alone is a command, not a new page
    let mut shown = use_signal(|| page.peek().clone());
    let prefs = app.prefs();
    let identity = use_memo(move || (prefs.read().mascot, prefs.read().language()));
    use_effect(move || {
        identity.read();
        shown.set(page.peek().clone());
    });
    rsx! {
        iframe {
            id: "mascot",
            class: if away { "medal away" } else { "medal" },
            title: app.strings().mascot,
            aria_hidden: away,
            tabindex: if away { "-1" } else { "0" },
            allow: "autoplay",
            srcdoc: "{shown}",
        }
    }
}

fn page(prefs: &Prefs, cycle: Cycle) -> String {
    let words = prefs.language().strings();
    let voice = match prefs.mascot {
        MascotChoice::Wheel => "wheel",
        MascotChoice::Triskele => "tri",
    };
    let config = json!({
        "mascot": voice, "accent": ACCENT, "roman": false, "levelMode": "plaque", "sound": prefs.sound,
        "level": cycle.level, "step": cycle.step, "length": cycle.length,
        "words": {
            "level": words.level_word, "adapted": words.adapted.trim_end_matches('.'),
            "regressed": words.regressed, "poke": words.poke,
        },
    });
    let fonts = font_faces();
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><style>{fonts}</style><style>{STYLE}</style></head>\
         <body><main class=\"grid\" id=\"grid\"></main><script>window.KARTRES={config};</script>\
         <script>{SCRIPT}</script></body></html>"
    )
}
