/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.758040
+ Revised: 	2026/12/23 16:27:03.613154
*/

//! The drawings of the workout screens.

use dioxus::prelude::*;
use kartres_training::Feel;

/// A small clock face.
#[component]
pub fn ClockFace() -> Element {
    rsx! {
        svg { view_box: "0 0 12 12", "aria-hidden": "true", fill: "none", stroke: "currentColor", stroke_width: "1.3", stroke_linecap: "round",
            circle { cx: "6", cy: "6", r: "5" }
            path { d: "M6 3v3l2 1.3" }
        }
    }
}

/// The gear that opens Settings.
#[component]
pub fn Gear() -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", "aria-hidden": "true", fill: "none", stroke: "currentColor", stroke_width: "1.6", stroke_linecap: "round",
            circle { cx: "12", cy: "12", r: "3.4" }
            circle { cx: "12", cy: "12", r: "7" }
            path { d: "M12 5V2.5M12 21.5V19M5 12H2.5M21.5 12H19M7 7 5.3 5.3M18.7 18.7 17 17M17 7l1.7-1.7M5.3 18.7 7 17" }
        }
    }
}

/// The climbing line that opens the history.
#[component]
pub fn Trace() -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", "aria-hidden": "true", fill: "none", stroke: "currentColor", stroke_width: "1.6", stroke_linecap: "round", stroke_linejoin: "round",
            path { d: "M4 3.5v16.5h16.5M7.5 15.5l4-5 3 2.5 5-7" }
        }
    }
}

/// A disc filled by how much the set took: empty for nothing, full for almost couldn't.
#[component]
pub fn FeelDisc(feel: Feel) -> Element {
    let height = 5 * feel as usize;
    let id = format!("feel-{}", feel as usize);
    rsx! {
        svg { view_box: "0 0 30 30", "aria-hidden": "true",
            circle { cx: "15", cy: "15", r: "12.5", fill: "none", stroke: "currentColor", stroke_width: "1.6", opacity: ".6" }
            clipPath { id: "{id}", rect { x: "0", y: "{25 - height}", width: "30", height: "{height}" } }
            circle { cx: "15", cy: "15", r: "10", fill: "var(--acc)", clip_path: "url(#{id})" }
        }
    }
}
