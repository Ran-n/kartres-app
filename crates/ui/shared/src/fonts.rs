/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.339041
+ Revised: 	2026/12/23 07:49:43.339041
*/

//! The bundled fonts, both SIL Open Font License 1.1: Grenze (headings, numbers, buttons) and Spectral (reading).

use dioxus::prelude::*;

const GRENZE: Asset = asset!("/assets/fonts/Grenze-Variable.ttf");
const SPECTRAL: Asset = asset!("/assets/fonts/Spectral-Regular.ttf");
const SPECTRAL_SEMIBOLD: Asset = asset!("/assets/fonts/Spectral-SemiBold.ttf");

/// The `@font-face` rules. Built here because only `asset!` knows where a file is served on each target.
#[must_use]
pub fn font_faces() -> String {
    let face = |family: &str, weight: &str, file: &Asset| {
        format!("@font-face{{font-family:\"{family}\";font-weight:{weight};font-display:block;src:url(\"{file}\")}}")
    };
    [
        face("Grenze", "100 900", &GRENZE),
        face("Spectral", "400", &SPECTRAL),
        face("Spectral", "600", &SPECTRAL_SEMIBOLD),
    ]
    .concat()
}
