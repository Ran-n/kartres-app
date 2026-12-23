/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 12:48:08.205618
+ Revised: 	2026/12/23 12:48:08.205618
*/

//! The phone's status and navigation bars, which the app draws behind. `packaging/android/MainActivity.kt` answers
//! for them; on every other target `KartresBars` is missing and nothing happens.

use dioxus::prelude::*;

/// Keeps the sizes of the bars in the page's `--bar-top` and `--bar-bottom`, which the stylesheet pads with.
const SIZES: &str = "const bars = window.KartresBars;
if (bars) {
  const fit = () => {
    const page = document.documentElement.style;
    page.setProperty('--bar-top', bars.top() + 'px');
    page.setProperty('--bar-bottom', bars.bottom() + 'px');
  };
  window.addEventListener('kartresbars', fit);
  matchMedia('(prefers-color-scheme:light)').addEventListener('change', () => window.barIcons?.());
  fit();
}";

/// Fits the page between the bars and keeps their icons readable: dark on the light theme, light on the dark one and
/// wherever `dusk` says the screen is dark in both.
pub fn use_bars(dusk: ReadSignal<bool>) {
    let prefs = crate::App::get().prefs();
    use_effect(|| {
        document::eval(SIZES);
    });
    use_effect(move || {
        let light = match (dusk(), prefs.read().theme) {
            (true, _) | (_, crate::Theme::Night) => "false",
            (_, crate::Theme::Day) => "true",
            (_, crate::Theme::System) => "matchMedia('(prefers-color-scheme:light)').matches",
        };
        document::eval(&format!(
            "window.barIcons = () => window.KartresBars?.icons({light}); window.barIcons();"
        ));
    });
}
