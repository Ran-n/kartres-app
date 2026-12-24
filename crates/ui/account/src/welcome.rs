/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:32:26.498044
+ Revised: 	2026/12/24 12:39:26.113323
*/

//! The first screen: an account is made, entered or recovered. Without a connection the app can be used at once.

use crate::field::{Field, Secret};
use crate::refusal::refusal;
use dioxus::prelude::*;
use kartres_i18n::Lang;
use kartres_ui_shared::{App, Door, Language, Rule, Typed, use_typed};

/// Where the privacy pages are: one in Galician, and the English one for every other language.
const PRIVACY: [&str; 2] = [
    "https://github.com/Ran-n/kartres-app/blob/main/PRIVACY.gl.md",
    "https://github.com/Ran-n/kartres-app/blob/main/PRIVACY.md",
];

/// The way in being shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    New,
    Known,
    Recovery,
}

/// Makes or enters an account. `start` begins without one, and is given only when the server can't be reached.
/// `on_back` leaves, when there is somewhere to go back to. A device that holds an account's training only lets that
/// account in.
#[component]
pub fn Welcome(on_in: EventHandler, start: Option<EventHandler>, on_back: Option<EventHandler>) -> Element {
    let app = App::get();
    let words = app.strings();
    let held = app.account().read().as_ref().map(|held| held.username.clone());
    let mut way = use_signal(|| held.is_some().then_some(Way::Known));
    // kept from one way in to the next
    let username = use_typed(|| held.clone().unwrap_or_default());
    let back = move |_| match way() {
        Some(Way::Recovery) => way.set(Some(Way::Known)),
        Some(_) if app.account().peek().is_none() => way.set(None),
        _ => {
            if let Some(leave) = on_back {
                leave.call(());
            }
        }
    };
    if let Some(shown) = way() {
        return rsx! {
            Entry { key: "{shown:?}", way: shown, username, fixed: held.is_some(), on_in, on_way: move |next| way.set(Some(next)), on_back: back }
        };
    }
    rsx! {
        main { class: "screen",
            div { class: "top",
                if on_back.is_some() {
                    button { r#type: "button", class: "quiet", "data-back": "", onclick: back, {words.back} }
                } else {
                    span {}
                }
                Language {}
            }
            div { class: "grow" }
            div { class: "centre brand",
                h1 { "Kartres" }
                p { class: "mute", {words.tagline} }
            }
            Rule {}
            p { class: "centre", {words.accounts.welcome} }
            div { class: "grow" }
            if let Some(start) = start {
                p { class: "mute centre", {words.accounts.offline} }
                button { r#type: "button", class: "act", onclick: move |_| start.call(()), {words.accounts.start} }
            }
            button { r#type: "button", class: if start.is_some() { "act alt" } else { "act" }, onclick: move |_| way.set(Some(Way::New)), {words.accounts.create} }
            button { r#type: "button", class: "act alt", onclick: move |_| way.set(Some(Way::Known)), {words.accounts.have_one} }
        }
    }
}

/// The form of one way in.
#[component]
fn Entry(
    way: Way,
    username: Typed,
    fixed: bool,
    on_in: EventHandler,
    on_way: EventHandler<Way>,
    on_back: EventHandler<MouseEvent>,
) -> Element {
    let app = App::get();
    let words = app.strings().accounts;
    let password = use_typed(String::new);
    let code = use_typed(String::new);
    let mut busy = use_signal(|| false);
    let mut wrong = use_signal(String::new);
    let submit = move |event: FormEvent| async move {
        event.prevent_default();
        if busy() {
            return;
        }
        busy.set(true);
        wrong.set(String::new());
        let door = match way {
            Way::New => Door::New,
            Way::Known => Door::Known,
            Way::Recovery => Door::Recovery(code.peek()),
        };
        match app.enter(door, username.peek(), password.peek()).await {
            Ok(()) => on_in.call(()),
            Err(err) => {
                let mismatch = if way == Way::Recovery {
                    words.wrong_code
                } else {
                    words.wrong
                };
                wrong.set(refusal(app.strings(), &err, mismatch));
                busy.set(false);
            }
        }
    };
    let (title, action) = match way {
        Way::New => (words.create, words.create),
        Way::Known => (words.sign_in, words.sign_in),
        Way::Recovery => (words.forgot, words.recover),
    };
    let ready = !username.get().trim().is_empty() && !password.get().is_empty();
    rsx! {
        main { class: "screen",
            div { class: "top",
                button { r#type: "button", class: "quiet", "data-back": "", onclick: on_back, {app.strings().back} }
            }
            h1 { {title} }
            Rule {}
            form { class: "fields", id: "entry", onsubmit: submit,
                Field { name: words.username, value: username, hint: if way == Way::New { words.username_hint } else { "" }, autocomplete: "username", fixed }
                if way == Way::Recovery {
                    Field { name: words.code, value: code, hint: words.recover_hint, autocomplete: "off" }
                }
                if way == Way::Known {
                    Secret { name: words.password, value: password, autocomplete: "current-password" }
                } else {
                    Secret { name: if way == Way::New { words.password } else { words.new_password }, value: password, hint: words.password_hint, autocomplete: "new-password" }
                }
            }
            p { class: "wrong", role: "alert", {wrong} }
            div { class: "grow" }
            if way == Way::New {
                a { class: "quiet link", href: PRIVACY[usize::from(app.lang() != Lang::Gl)], target: "_blank", {words.privacy} }
            }
            if way == Way::Known {
                button { r#type: "button", class: "quiet", onclick: move |_| on_way.call(Way::Recovery), {words.forgot} }
            }
            button { r#type: "submit", form: "entry", class: "act", disabled: busy() || !ready, {if busy() { words.fetching } else { action }} }
        }
    }
}
