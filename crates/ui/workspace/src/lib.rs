/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.462068
+ Revised: 	2026/12/23 12:48:12.099610
*/

//! The shell: it holds the state, shows one screen at a time and keeps the mascot mounted beside it.

use dioxus::prelude::*;
use kartres_ui_mascot::Mascot;
use kartres_ui_settings::Settings;
use kartres_ui_shared::{App, Look, use_bars};
use kartres_ui_workout::{Session, SessionEnd, Today};

/// The screen shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Today,
    Session,
    End,
    Settings,
}

/// The whole app.
#[component]
pub fn Shell() -> Element {
    let app = App::provide();
    let mut screen = use_signal(|| Screen::Today);
    use_ticker(app);
    use_bars(use_memo(move || screen() == Screen::End).into());
    let finished = move |()| {
        let done = app.training().peek().summary.is_some();
        screen.set(if done { Screen::End } else { Screen::Today });
    };
    let theme = app.prefs().read().theme.class();
    rsx! {
        Look {}
        div { class: "app {theme}", lang: app.lang().code(),
            if (app.unsaved)() {
                div { class: "notice", role: "alert", {app.strings().not_saved} }
            }
            Mascot { away: screen() != Screen::End }
            match screen() {
                Screen::Today => rsx! { Today { on_begin: move |()| screen.set(Screen::Session), on_settings: move |()| screen.set(Screen::Settings) } },
                Screen::Session => rsx! { Session { on_end: finished } },
                Screen::End => rsx! { SessionEnd { on_done: move |()| screen.set(Screen::Today) } },
                Screen::Settings => rsx! { Settings { on_back: move |()| screen.set(Screen::Today) } },
            }
        }
    }
}

/// Moves the app's time on every second, on the page's own timer: it is the one timer every target has.
fn use_ticker(app: App) {
    use_future(move || async move {
        let mut beat = document::eval("setInterval(() => dioxus.send(0), 1000); await new Promise(() => {});");
        while beat.recv::<i32>().await.is_ok() {
            app.tick();
        }
        tracing::error!("the page's timer stopped");
    });
}
