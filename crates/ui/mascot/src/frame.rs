/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:42.818461
+ Revised: 	2026/12/24 12:39:30.156276
*/

//! The frame the mascot lives in.

use dioxus::prelude::*;
use kartres_training::Cycle;
use kartres_ui_shared::{App, Looks, Prefs, font_faces};
use serde_json::json;

use crate::command::{Sound, sound};

const SCRIPT: &str = include_str!("../assets/mascot.js");
const STYLE: &str = include_str!("../assets/mascot.css");

/// The mascot's frame. It stays mounted for the app's whole life; `away` moves it out of sight. A new figure or
/// language builds it again.
#[component]
pub fn Mascot(away: bool) -> Element {
    let app = App::get();
    let page = use_memo(move || {
        let prefs = app.prefs().read().clone();
        page(&prefs, app.looks(), app.training().peek().cycle)
    });
    // the frame keeps the page it was built with: the sound switch alone is a command, not a new page, wherever it was
    // switched
    let sounds = use_memo(move || app.prefs().read().sound);
    use_effect(move || sound(if sounds() { Sound::On } else { Sound::Off }));
    let mut shown = use_signal(|| page.peek().clone());
    let prefs = app.prefs();
    let identity = use_memo(move || (app.looks(), prefs.read().language()));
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

fn page(prefs: &Prefs, looks: Looks, cycle: Cycle) -> String {
    let (lang, words) = (prefs.language().code(), prefs.language().strings());
    let config = json!({
        "mascot": looks.mascot.voice(), "accent": looks.accent.hex(), "roman": looks.roman, "levelMode": looks.level.code(), "sound": prefs.sound,
        "level": cycle.level, "step": cycle.step, "length": cycle.length,
        "words": {
            "level": words.level_word, "adapted": words.adapted.trim_end_matches('.'),
            "regressed": words.regressed, "poke": words.poke,
        },
    });
    let fonts = font_faces();
    format!(
        "<!DOCTYPE html><html lang=\"{lang}\"><head><meta charset=\"utf-8\"><style>{fonts}</style><style>{STYLE}</style></head>\
         <body><main class=\"grid\" id=\"grid\"></main><script>window.KARTRES={config};</script>\
         <script>{SCRIPT}</script></body></html>"
    )
}
