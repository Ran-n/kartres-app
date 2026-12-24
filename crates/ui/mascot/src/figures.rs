/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 08:00:45.971606
+ Revised: 	2026/12/24 09:53:49.583586
*/

//! The mascots to choose from: the free ones as line drawings, the subscription's as pictures of the mascot itself.

use dioxus::prelude::*;
use kartres_ui_shared::MascotChoice;

/// One arm of the triskele: the spiral of the mascot's own figure.
const ARM: &str = "M0.0 0.0L0.7 -4.9L2.0 -9.7L3.7 -14.2L5.9 -18.5L8.5 -22.5L11.5 -26.2L14.9 -29.4L18.5 -32.3L22.4 -34.7L26.5 -36.6L30.8 -38.1L35.1 -39.0L39.5 -39.5L43.8 -39.6L48.0 -39.1L52.2 -38.2L56.2 -36.9L59.9 -35.1L63.4 -33.0L66.6 -30.6L69.5 -27.8L72.1 -24.8L74.2 -21.6L76.0 -18.2L77.4 -14.6L78.3 -11.0L78.9 -7.4L79.0 -3.7L78.8 -0.1L78.2 3.4L77.2 6.7L75.8 9.9L74.2 12.9L72.2 15.6L70.0 18.1L67.6 20.3L65.0 22.1L62.2 23.7L59.3 24.9L56.4 25.8L53.4 26.3L50.5 26.5L47.6 26.4L44.7 25.9L42.0 25.2L39.4 24.2L37.0 22.9L34.8 21.4L32.8 19.7L31.1 17.8L29.6 15.8L28.3 13.6L27.3 11.4L26.6 9.1L26.2 6.8L26.0 4.5L26.1 2.3L26.4 0.1L27.0 -1.9L27.7 -3.9L28.7 -5.7L29.8 -7.3L31.1 -8.8L32.5 -10.1L34.0 -11.2L35.6 -12.1L37.2 -12.7L38.9 -13.2L40.5 -13.5L42.1 -13.6L43.7 -13.5L45.2 -13.2L46.6 -12.7L47.9 -12.1L49.1 -11.4L50.1 -10.6L51.0 -9.7L51.8 -8.7L52.4 -7.7L52.9 -6.6L53.2 -5.6L53.4 -4.5L53.4 -3.5L53.3 -2.5L53.1 -1.6L52.8 -0.8L52.4 -0.1L51.9 0.6L51.3 1.1L50.8 1.5";

/// The subscription's mascots, drawn by `packaging/mascot_pictures.py` from their own code.
const PICTURES: [(MascotChoice, Asset); 9] = [
    (MascotChoice::Stag, asset!("/assets/pictures/stag.webp")),
    (MascotChoice::Serpent, asset!("/assets/pictures/snake.webp")),
    (MascotChoice::Spiral, asset!("/assets/pictures/spiral.webp")),
    (MascotChoice::Oak, asset!("/assets/pictures/oak.webp")),
    (MascotChoice::Labyrinth, asset!("/assets/pictures/maze.webp")),
    (MascotChoice::Torc, asset!("/assets/pictures/torc.webp")),
    (MascotChoice::Rosette, asset!("/assets/pictures/rose.webp")),
    (MascotChoice::Tetraskele, asset!("/assets/pictures/tetra.webp")),
    (MascotChoice::Dna, asset!("/assets/pictures/dna.webp")),
];

/// The drawing of a mascot.
#[component]
pub fn Figure(mascot: MascotChoice) -> Element {
    match mascot {
        MascotChoice::Wheel => rsx! { Wheel {} },
        MascotChoice::Triskele => rsx! { Triskele {} },
        paid => rsx! {
            for (_, picture) in PICTURES.into_iter().filter(|(mascot, _)| *mascot == paid) {
                img { src: picture, alt: "", width: "120", height: "120", loading: "lazy" }
            }
        },
    }
}

#[component]
fn Wheel() -> Element {
    rsx! {
        svg { view_box: "-110 -110 220 220", "aria-hidden": "true", stroke_width: "8",
            circle { r: "68" }
            for i in 0..8 {
                g { key: "{i}", transform: "rotate({i * 45})",
                    path { d: "M0 -26V-96" }
                    circle { cy: "-99", r: "5", fill: "currentColor" }
                }
            }
            circle { class: "heart", r: "18" }
        }
    }
}

#[component]
fn Triskele() -> Element {
    rsx! {
        svg { view_box: "-110 -110 220 220", "aria-hidden": "true", stroke_width: "9",
            for i in 0..3 {
                path { key: "{i}", transform: "rotate({i * 120 - 90})", d: ARM }
            }
            circle { class: "heart", r: "9" }
        }
    }
}
