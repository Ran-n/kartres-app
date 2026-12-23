/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.462068
+ Revised: 	2026/12/23 13:14:41.821512
*/

//! The shell: it holds the state, shows one screen at a time and keeps the mascot mounted beside it.

use dioxus::prelude::*;
use kartres_ui_mascot::Mascot;
use kartres_ui_onboarding::{Onboarding, Waking, Week};
use kartres_ui_settings::Settings;
use kartres_ui_shared::{App, Look, use_bars};
use kartres_ui_workout::{Session, SessionEnd, Today};
use kartres_workout::{Event, Plan, Profile};

/// The screen shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Onboarding,
    Waking,
    Week,
    Today,
    Session,
    End,
    Settings,
}

/// The whole app.
#[component]
pub fn Shell() -> Element {
    let app = App::provide();
    let mut screen = use_signal(|| first_screen(app));
    // the mascot has the whole screen, which is dark in every theme
    let staged = use_memo(move || matches!(screen(), Screen::End | Screen::Waking));
    use_ticker(app);
    use_bars(staged.into());
    let finished = move |()| {
        let done = app.training().peek().summary.is_some();
        screen.set(if done { Screen::End } else { Screen::Today });
    };
    let planned = move |profile: Profile| {
        let plan = Plan::make(&profile);
        app.log(Event::Planned { profile, plan });
        screen.set(Screen::Waking);
    };
    let begin = move |()| {
        kartres_ui_mascot::wake();
        // a session left open goes on: the new plan starts with the next one
        if app.training().peek().live.is_none() {
            let day = app.training().peek().next_day;
            app.log(Event::Started { day });
        }
        screen.set(Screen::Session);
    };
    // the questions can be left only when there is a plan to go back to
    let leave = app
        .training()
        .read()
        .profile
        .is_some()
        .then(|| EventHandler::new(move |()| screen.set(Screen::Settings)));
    let theme = app.prefs().read().theme.class();
    rsx! {
        Look {}
        div { class: "app {theme}", lang: app.lang().code(),
            if (app.unsaved)() {
                div { class: "notice", role: "alert", {app.strings().not_saved} }
            }
            Mascot { away: !staged() }
            match screen() {
                Screen::Onboarding => rsx! { Onboarding { on_done: planned, on_back: leave } },
                Screen::Waking => rsx! { Waking { on_done: move |()| screen.set(Screen::Week) } },
                Screen::Week => rsx! { Week { on_begin: begin, on_later: move |()| screen.set(Screen::Today) } },
                Screen::Today => rsx! { Today { on_begin: move |()| screen.set(Screen::Session), on_settings: move |()| screen.set(Screen::Settings) } },
                Screen::Session => rsx! { Session { on_end: finished } },
                Screen::End => rsx! { SessionEnd { on_done: move |()| screen.set(Screen::Today) } },
                Screen::Settings => rsx! { Settings { on_back: move |()| screen.set(Screen::Today), on_replan: move |()| screen.set(Screen::Onboarding) } },
            }
        }
    }
}

/// The questions come first, except in a session left open by a version that never asked them.
fn first_screen(app: App) -> Screen {
    let training = app.training();
    let training = training.peek();
    if training.profile.is_none() && training.live.is_none() {
        Screen::Onboarding
    } else {
        Screen::Today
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
