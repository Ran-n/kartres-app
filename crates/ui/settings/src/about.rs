/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 08:00:40.030634
+ Revised: 	2026/12/23 08:00:40.030634
*/

//! Who made the app, and under what terms.

use dioxus::prelude::*;
use kartres_i18n::fill;
use kartres_ui_shared::App;

const BREREN: Asset = asset!("/assets/breren-logo.svg");
/// The licence's version, as the LICENSE file names it.
const LICENCE_VERSION: &str = "2.0";

/// The About section.
#[component]
pub fn About() -> Element {
    let words = App::get().strings();
    rsx! {
        section { class: "about", aria_label: words.about,
            a { href: "https://breren.com", target: "_blank", aria_label: "Breren", img { src: BREREN, alt: "" } }
            div { {words.tagline} }
            div { class: "mute", {fill(words.made_by, &["Ran#"])} }
            small { "Kartres · " {fill(words.version, &[env!("CARGO_PKG_VERSION")])} " · " {fill(words.licence, &[LICENCE_VERSION])} }
            small { {words.fonts} }
        }
    }
}
