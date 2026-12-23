/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 16:33:51.188007
+ Revised: 	2026/12/23 16:42:56.922812
*/

//! The subscription: what it gives and costs, or until when it runs. It is paid and cancelled on Stripe's own pages,
//! in the browser; meanwhile this screen asks the server now and then whether it went through.

use dioxus::prelude::*;
use kartres_i18n::{Lang, fill};
use kartres_remote::{Offer, Remote, RemoteError};
use kartres_ui_shared::words::short_date;
use kartres_ui_shared::{App, Rule, open_page};

/// Seconds between two looks at whether the payment went through.
const LOOK_EVERY_S: i64 = 5;

/// The subscription's screen.
#[component]
pub fn Subscription(on_back: EventHandler, on_account: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    let shop = words.shop;
    let mut open = use_signal(|| false);
    let mut wrong = use_signal(|| "");
    let turn = use_memo(move || open().then(|| app.now() / LOOK_EVERY_S));
    use_effect(move || {
        if turn().is_some() {
            app.send();
        }
    });
    let mut opened = move |url: Result<String, RemoteError>| match url {
        Ok(url) => {
            open_page(&url);
            open.set(true);
            wrong.set("");
        }
        Err(RemoteError::Offline) => wrong.set(words.accounts.unreachable),
        Err(err) if err.is("subscriptions_closed") => wrong.set(shop.closed),
        // it went through somewhere else: the next round of syncing says so
        Err(err) if err.is("already_subscribed") => app.send(),
        Err(_) => wrong.set(words.accounts.failed),
    };
    let pay = move |()| async move { opened(app.asking(async |s| s.checkout(app.lang().code()).await).await) };
    let manage = move |_| async move { opened(app.asking(async |s| s.portal().await).await) };
    let subscribed = app.subscribed();
    let account = app.account();
    let held = account
        .read()
        .as_ref()
        .map(|held| held.subscription.clone())
        .unwrap_or_default();
    rsx! {
        main { class: "screen",
            h1 { {shop.title} }
            Rule {}
            if subscribed {
                p { class: "gain", {shop.active} }
                if let Some(until) = held.until.as_deref().and_then(kartres_clock::parse_time) {
                    p { {fill(if held.renews { shop.renews } else { shop.ends }, &[&short_date(app.lang(), until)])} }
                }
            }
            ul { class: "pitch",
                for line in shop.pitch {
                    li { key: "{line}", {line} }
                }
            }
            p { class: "mute", {shop.free} }
            div { class: "grow" }
            p { class: "wrong", role: "alert", {wrong} }
            if open() && !subscribed {
                p { class: "mute centre", role: "status", {shop.finish} }
            }
            if !subscribed {
                Pay { signed_in: account.read().is_some(), on_pay: pay, on_account }
            } else if held.source.as_deref() == Some("stripe") {
                button { r#type: "button", class: "act alt", onclick: manage, {shop.manage} }
            }
            div { class: "centre",
                button { r#type: "button", class: "quiet", "data-back": "", onclick: move |_| on_back.call(()), {words.back} }
            }
        }
    }
}

/// The price and the button, or why there is none.
#[component]
fn Pay(signed_in: bool, on_pay: EventHandler, on_account: EventHandler) -> Element {
    let app = App::get();
    let words = app.strings();
    let offer = use_resource(|| async { Remote::default().offer().await });
    if !signed_in {
        return rsx! {
            p { class: "centre", {words.shop.account_first} }
            button { r#type: "button", class: "act", onclick: move |_| on_account.call(()), {words.accounts.create} }
        };
    }
    match &*offer.read() {
        None => rsx! { p { class: "mute centre", {words.accounts.fetching} } },
        Some(Err(_)) => rsx! { p { class: "mute centre", {words.accounts.unreachable} } },
        Some(Ok(offer)) if !offer.available => rsx! { p { class: "mute centre", {words.shop.closed} } },
        Some(Ok(offer)) => rsx! {
            p { class: "centre", {fill(words.shop.price, &[&price(app.lang(), offer)])} }
            button { r#type: "button", class: "act", onclick: move |_| on_pay.call(()), {words.shop.subscribe} }
        },
    }
}

/// A price as the language writes it: `€2.99`, `2,99 €`.
fn price(lang: Lang, offer: &Offer) -> String {
    let (whole, cents) = (offer.amount / 100, offer.amount % 100);
    let sign = match offer.currency.as_str() {
        "eur" => "€".to_owned(),
        other => other.to_uppercase(),
    };
    match lang {
        Lang::En => format!("{sign}{whole}.{cents:02}"),
        _ => format!("{whole},{cents:02}\u{a0}{sign}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_price_follows_the_language() {
        let offer = Offer {
            available: true,
            amount: 299,
            currency: "eur".into(),
        };
        assert_eq!(price(Lang::En, &offer), "€2.99");
        assert_eq!(price(Lang::Gl, &offer), "2,99\u{a0}€");
    }
}
