/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 11:41:54.106102
+ Revised: 	2026/12/27 11:53:35.425584
*/

//! The one way to change the language: the flag of the one in use, which opens a list where each language is its flag and
//! its own name.

use crate::App;
use dioxus::prelude::*;
use kartres_i18n::Lang;

/// The flag of `lang`, always the same size. The name stands beside it or in the button's label, so it is only seen.
#[component]
fn Flag(lang: Lang) -> Element {
    let file = match lang {
        Lang::Gl => include_str!("../assets/flags/gl.svg"),
        Lang::En => include_str!("../assets/flags/gb.svg"),
        Lang::Es => include_str!("../assets/flags/es.svg"),
        Lang::Pt => include_str!("../assets/flags/pt.svg"),
        Lang::Fr => include_str!("../assets/flags/fr.svg"),
        Lang::De => include_str!("../assets/flags/de.svg"),
        Lang::Eo => include_str!("../assets/flags/eo.svg"),
    };
    rsx! { span { class: "flag", aria_hidden: true, dangerous_inner_html: file } }
}

/// Once the list is open: in Settings it may end under the screen's edge, and Escape closes it wherever the focus is. The
/// listener goes with the list.
const OPENED: &str = "
    document.querySelector('.languages ul')?.scrollIntoView({ block: 'nearest' });
    const heard = event => {
      const veil = document.querySelector('.languages .veil');
      if (veil && event.key !== 'Escape') return;
      removeEventListener('keydown', heard);
      if (!veil) return;
      veil.click();
      document.querySelector('.languages > button')?.focus({ preventScroll: true });
    };
    addEventListener('keydown', heard);";

/// The button and its list. `named` writes the language beside the flag, for Settings; without it the flag stands alone,
/// for the screens before it.
#[component]
pub fn Languages(#[props(default)] named: bool) -> Element {
    let app = App::get();
    let current = app.lang();
    let label = format!("{}: {}", app.strings().language, current.name());
    let mut is_open = use_signal(|| false);
    use_effect(move || {
        if is_open() {
            document::eval(OPENED);
        }
    });
    rsx! {
        div { class: "languages",
            button {
                r#type: "button",
                class: if named { "named" } else { "alone" },
                title: "{label}",
                aria_label: "{label}",
                aria_expanded: is_open(),
                onclick: move |_| is_open.toggle(),
                Flag { lang: current }
                if named {
                    span { {current.name()} }
                }
            }
            if is_open() {
                // a press anywhere else closes the list, and so does Android's Back (packaging/android/MainActivity.kt)
                div { class: "veil", "data-back": "", onclick: move |_| is_open.set(false) }
                ul {
                    for lang in Lang::ALL {
                        li { key: "{lang.code()}",
                            button {
                                r#type: "button",
                                lang: lang.code(),
                                aria_current: if lang == current { "true" },
                                onclick: move |_| {
                                    app.set_prefs(|p| p.lang = Some(lang.code().into()));
                                    is_open.set(false);
                                    document::eval("document.querySelector('.languages > button')?.focus({ preventScroll: true });");
                                },
                                Flag { lang }
                                span { {lang.name()} }
                            }
                        }
                    }
                }
            }
        }
    }
}
