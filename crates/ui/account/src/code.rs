/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:08.272643
+ Revised: 	2026/12/27 11:41:54.897121
*/

//! The recovery code: shown until the person says they kept it.

use dioxus::prelude::*;
use kartres_ui_shared::{App, Languages, Rule, copy};

/// The code of an account just made or recovered.
#[component]
pub fn Code(on_kept: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings().accounts;
    let mut copied = use_signal(|| false);
    let account = app.account();
    let code = use_hook(|| account.peek().as_ref().and_then(|held| held.recovery_code.clone()));
    let code = code.unwrap_or_default();
    let on_copy = {
        let code = code.clone();
        move |_| {
            copy(&code);
            copied.set(true);
        }
    };
    let kept = move |_| {
        app.code_kept();
        on_kept.call(());
    };
    rsx! {
        main { class: "screen",
            div { class: "top",
                span {}
                Languages {}
            }
            h1 { {words.code_title} }
            Rule {}
            p { class: "mute", {words.code_hint} }
            div { class: "grow" }
            div { class: "panel code", {code} }
            div { class: "centre",
                button { r#type: "button", class: "quiet", aria_live: "polite", onclick: on_copy, {if copied() { words.copied } else { words.copy }} }
            }
            div { class: "grow" }
            button { r#type: "button", class: "act", onclick: kept, {words.code_kept} }
        }
    }
}
