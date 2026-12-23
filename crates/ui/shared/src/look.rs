/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.459796
+ Revised: 	2026/12/23 22:26:54.884231
*/

//! The stylesheet, the fonts and the page's title.

use crate::font_faces;
use dioxus::prelude::*;

const STYLE: &str = include_str!("../assets/forged.css");

/// Puts the Forged look on the page. It goes first in the app: the styles are part of the same drawing as the first
/// screen, while what `document::Style` adds to the head comes after it, and the screen shows without them for a moment.
#[component]
pub fn Look() -> Element {
    // a screen reader says it; the desktop's and the phone's page is called "Dioxus app" otherwise
    use_effect(|| {
        document::eval("document.title = 'Kartres';");
    });
    rsx! {
        style { {font_faces()} }
        style { {STYLE} }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
    }
}
