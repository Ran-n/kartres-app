/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 08:00:40.030634
+ Revised: 	2026/12/24 13:47:22.765761
*/

//! Who made the app, under what terms, and where to find the rest.

use dioxus::prelude::*;
use kartres_i18n::fill;
use kartres_ui_shared::{App, privacy_page, save_file};

const BREREN: Asset = asset!("/assets/breren-logo.svg");
/// The licence's version, as the LICENSE file names it.
const LICENCE_VERSION: &str = "2.1";
const SOURCE: &str = "https://github.com/Ran-n/kartres-app";
const CONTACT: &str = "mailto:ran.hash@proton.me";
/// The licences of the crates and typefaces inside the app; `packaging/licences/make.sh` writes it.
const THIRD_PARTY: &str = include_str!("../assets/third-party-licences.txt");

/// The About section.
#[component]
pub fn About() -> Element {
    let app = App::get();
    let words = app.strings();
    let mut saved = use_signal(String::new);
    let third_party = move |_| async move {
        saved.set(match save_file("kartres-licences.txt", THIRD_PARTY).await {
            Some(place) => fill(words.accounts.exported, &[&place]),
            None => words.accounts.failed.into(),
        });
    };
    let made = option_env!("KARTRES_RELEASE_TARGET").unwrap_or(words.from_source);
    let page = |path: &str| format!("{SOURCE}/{path}");
    let links = [
        (words.source_code, SOURCE.to_owned()),
        (words.releases, page("releases")),
        (words.changelog, page("blob/main/CHANGELOG.md")),
        (words.report, page("issues")),
        (words.accounts.privacy, privacy_page(app.lang()).to_owned()),
    ];
    rsx! {
        section { class: "about", aria_label: words.about,
            a { href: "https://breren.com", target: "_blank", aria_label: "Breren", img { src: BREREN, alt: "" } }
            div { {words.tagline} }
            div { class: "mute", a { href: CONTACT, target: "_blank", {fill(words.made_by, &["Ran#"])} } }
            small { "Kartres · " {fill(words.version, &[env!("CARGO_PKG_VERSION")])} " · {made}" }
            small { class: "links",
                a { href: page("blob/main/LICENSE"), target: "_blank", {fill(words.licence, &[LICENCE_VERSION])} }
                for (name, address) in links {
                    a { key: "{address}", href: "{address}", target: "_blank", {name} }
                }
                button { r#type: "button", onclick: third_party, {words.third_party} }
            }
            if !saved.read().is_empty() {
                small { role: "status", {saved} }
            }
            small { {words.fonts} }
        }
    }
}
