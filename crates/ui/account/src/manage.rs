/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:16.292595
+ Revised: 	2026/12/24 13:47:21.297703
*/

//! The account in Settings: whether everything is saved, the devices signed in, the data, and the ways out.

use crate::part::{Delete, Password, SignOut};
use crate::refusal::refusal;
use dioxus::prelude::*;
use kartres_i18n::fill;
use kartres_ui_shared::{App, Fold, Rule, Sync, save_file};

/// The account's screen. `on_out` follows leaving the account, whichever way; `sign_in` is for a session the server ended.
#[component]
pub fn Manage(on_back: EventHandler, on_out: EventHandler, sign_in: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    let account = app.account();
    use_effect(move || {
        if account.read().is_none() {
            on_out.call(());
        }
    });
    let Some(held) = account() else { return rsx! {} };
    rsx! {
        main { class: "screen",
            h1 { {held.username} }
            Standing { expired: held.token.is_none(), on_sign_in: sign_in }
            Rule {}
            div { class: "menu",
                if held.token.is_some() {
                    Devices {}
                    Password {}
                    Download {}
                    Delete {}
                }
                SignOut {}
            }
            div { class: "grow" }
            div { class: "centre",
                button { r#type: "button", class: "quiet", "data-back": "", onclick: move |_| on_back.call(()), {words.back} }
            }
        }
    }
}

/// Whether everything done here is in the account.
#[component]
fn Standing(expired: bool, on_sign_in: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings().accounts;
    if expired {
        return rsx! {
            p { class: "wrong", {words.expired} }
            button { r#type: "button", class: "act", onclick: move |_| on_sign_in.call(()), {words.sign_in} }
        };
    }
    let text = match app.syncing()() {
        Sync::Done => words.saved.into(),
        Sync::Busy | Sync::BusyAgain => words.saving.into(),
        stopped @ (Sync::Offline | Sync::Failed) => match (app.waiting(), stopped) {
            (0, _) => words.saved.into(),
            (waiting, Sync::Offline) => fill(words.waiting, &[&waiting.to_string()]),
            // the server took it, but there is no room here for what it answered
            _ if (app.unsaved)() => app.strings().not_saved.into(),
            (waiting, _) => fill(words.refused, &[&waiting.to_string()]),
        },
    };
    rsx! { p { class: "mute", role: "status", {text} } }
}

/// The devices signed in, and signing the others out.
#[component]
fn Devices() -> Element {
    let app = App::get();
    let words = app.strings().accounts;
    let mut devices = use_resource(move || async move { app.asking(async |signed| signed.sessions().await).await });
    let mut wrong = use_signal(String::new);
    let sign_out = move |_| async move {
        let done = app.asking(async |signed| signed.sign_out_others().await).await;
        wrong.set(done.map_or_else(
            |err| {
                tracing::warn!(%err, "the other devices are still signed in");
                refusal(app.strings(), &err, words.wrong)
            },
            |()| String::new(),
        ));
        devices.restart();
    };
    let shown = devices.read();
    let value = match &*shown {
        Some(Ok(list)) => list.len().to_string(),
        _ => String::new(),
    };
    rsx! {
        Fold { name: words.devices, value,
            match &*shown {
                Some(Ok(list)) => rsx! {
                    ul { class: "plain",
                        for (i, device) in list.iter().enumerate() {
                            li { key: "{i}",
                                {device.device_name.clone()}
                                if device.current {
                                    span { class: "mute", " ({words.this_one})" }
                                }
                            }
                        }
                    }
                    if list.len() > 1 {
                        button { r#type: "button", class: "act alt", onclick: sign_out, {words.sign_out_others} }
                    }
                    p { class: "wrong", role: "alert", {wrong} }
                },
                Some(Err(err)) => rsx! {
                    p { class: "wrong", {refusal(app.strings(), err, words.wrong)} }
                    button { r#type: "button", class: "act alt", onclick: move |_| devices.restart(), {words.retry} }
                },
                None => rsx! { p { class: "mute", {words.fetching} } },
            }
        }
    }
}

/// Everything the server holds, as a file.
#[component]
fn Download() -> Element {
    let app = App::get();
    let words = app.strings().accounts;
    let mut said = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let fetch = move |_| async move {
        busy.set(true);
        said.set(match app.asking(async |signed| signed.export().await).await {
            Ok(text) => match save_file("kartres.json", &text).await {
                Some(place) => fill(words.exported, &[&place]),
                None => words.failed.into(),
            },
            Err(err) => refusal(app.strings(), &err, words.wrong),
        });
        busy.set(false);
    };
    rsx! {
        section {
            button { r#type: "button", class: "line", disabled: busy(), onclick: fetch,
                span { class: "name", {words.export} }
            }
            if !said.read().is_empty() {
                p { class: "mute said", role: "status", {said} }
            }
        }
    }
}
