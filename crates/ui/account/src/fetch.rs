//! After signing in, until everything the account holds has come down. The questions wait for it: a new plan would replace
//! the one the account has.

use dioxus::prelude::*;
use kartres_ui_shared::{App, Languages, Loss, Rule, Sync};

/// Waits for the account's training, and says so when it can't come. `on_out` follows signing out.
#[component]
pub fn Fetch(on_in: EventHandler, on_out: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings().accounts;
    use_effect(move || {
        if app.account().read().is_none() {
            on_out.call(());
        } else if !app.is_fetching() {
            on_in.call(());
        }
    });
    let stopped = match (app.syncing())() {
        _ if app.account().read().as_ref().is_some_and(|held| held.token.is_none()) => Some(words.expired),
        Sync::Offline => Some(words.unreachable),
        Sync::Failed => Some(words.failed),
        Sync::Done | Sync::Busy | Sync::BusyAgain => None,
    };
    let leave = move |_| async move {
        // nothing was trained here yet, so nothing can be lost
        if app.sign_out(Loss::Accepted).await.is_err() {
            tracing::warn!("still signed in");
        }
    };
    rsx! {
        main { class: "screen",
            div { class: "top",
                span {}
                Languages {}
            }
            h1 { {words.title} }
            Rule {}
            div { class: "grow" }
            p { class: "centre", role: "status", {stopped.unwrap_or(words.fetching)} }
            div { class: "grow" }
            if stopped.is_some() {
                button { r#type: "button", class: "act", onclick: move |_| app.send(), {words.retry} }
                button { r#type: "button", class: "quiet", onclick: leave, {words.sign_out} }
            }
        }
    }
}
