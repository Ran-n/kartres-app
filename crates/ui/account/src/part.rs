/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:18.492773
+ Revised: 	2026/12/23 15:32:18.492773
*/

//! What changes a person's account and can't be taken back lightly: the password, signing out and deleting.

use crate::field::Secret;
use crate::refusal::refusal;
use dioxus::prelude::*;
use kartres_i18n::fill;
use kartres_ui_shared::{App, Fold, Loss};

/// Changes the password.
#[component]
pub fn Password() -> Element {
    let app = App::get();
    let words = app.strings().accounts;
    let mut current = use_signal(String::new);
    let mut new = use_signal(String::new);
    let mut said = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let submit = move |event: FormEvent| async move {
        event.prevent_default();
        busy.set(true);
        let answer = app.change_password(&current(), &new()).await;
        busy.set(false);
        match answer {
            Ok(()) => {
                current.set(String::new());
                new.set(String::new());
                said.set(words.changed.into());
            }
            Err(err) => said.set(refusal(app.strings(), &err, words.wrong)),
        }
    };
    rsx! {
        Fold { name: words.change_password, value: "",
            form { class: "fields", onsubmit: submit,
                Secret { name: words.current_password, value: current, autocomplete: "current-password" }
                Secret { name: words.new_password, value: new, hint: words.password_hint, autocomplete: "new-password" }
                p { class: "wrong", role: "status", {said} }
                button { r#type: "submit", class: "act alt", disabled: busy() || current.read().is_empty() || new.read().is_empty(), {words.change_password} }
            }
        }
    }
}

/// Signs out, asking first when something would be lost.
#[component]
pub fn SignOut(on_out: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings().accounts;
    let mut lost = use_signal(|| 0_usize);
    let mut busy = use_signal(|| false);
    let leave = move |loss: Loss| async move {
        busy.set(true);
        match app.sign_out(loss).await {
            Ok(()) => on_out.call(()),
            Err(waiting) => {
                lost.set(waiting);
                busy.set(false);
            }
        }
    };
    rsx! {
        Fold { name: words.sign_out, value: "",
            if lost() == 0 {
                p { class: "mute", {words.sign_out_hint} }
                button { r#type: "button", class: "act alt", disabled: busy(), onclick: move |_| leave(Loss::Refused), {words.sign_out} }
            } else {
                p { class: "wrong", role: "alert", {fill(words.sign_out_loses, &[&lost().to_string()])} }
                button { r#type: "button", class: "act alt", disabled: busy(), onclick: move |_| leave(Loss::Accepted), {words.sign_out_anyway} }
            }
        }
    }
}

/// Deletes the account, once its password is given.
#[component]
pub fn Delete(on_out: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings().accounts;
    let password = use_signal(String::new);
    let mut wrong = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let submit = move |event: FormEvent| async move {
        event.prevent_default();
        busy.set(true);
        match app.delete_account(&password()).await {
            Ok(()) => on_out.call(()),
            Err(err) => {
                wrong.set(refusal(app.strings(), &err, words.wrong));
                busy.set(false);
            }
        }
    };
    rsx! {
        Fold { name: words.delete, value: "",
            p { class: "mute", {words.delete_hint} }
            form { class: "fields", onsubmit: submit,
                Secret { name: words.password, value: password, autocomplete: "current-password" }
                p { class: "wrong", role: "alert", {wrong} }
                button { r#type: "submit", class: "act", disabled: busy() || password.read().is_empty(), {words.delete} }
            }
        }
    }
}
