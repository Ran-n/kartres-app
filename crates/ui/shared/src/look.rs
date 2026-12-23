/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.459796
+ Revised: 	2026/12/23 07:49:43.459796
*/

//! The stylesheet and the fonts, for the page's head.

use crate::font_faces;
use dioxus::prelude::*;

const STYLE: &str = include_str!("../assets/forged.css");

/// Puts the Forged look on the page.
#[component]
pub fn Look() -> Element {
    rsx! {
        document::Style { {font_faces()} }
        document::Style { {STYLE} }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
    }
}
