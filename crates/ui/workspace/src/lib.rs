/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.462068
+ Revised: 	2026/12/27 11:41:55.702213
*/

//! The shell: it holds the state, shows one screen at a time and keeps the mascot mounted beside it.

use dioxus::prelude::*;
use kartres_remote::Remote;
use kartres_ui_account::{Code, Fetch, Manage, Welcome};
use kartres_ui_history::History;
use kartres_ui_mascot::Mascot;
use kartres_ui_onboarding::{Onboarding, Waking, Week};
use kartres_ui_pro::Pro;
use kartres_ui_settings::Settings;
use kartres_ui_shared::{App, Look, use_bars, use_heading};
use kartres_ui_shop::Subscription;
use kartres_ui_updates::{News, use_updates};
use kartres_ui_workout::{Session, SessionEnd, Today};
use kartres_workout::{Condition, Event, Plan, Profile};

/// The screen shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Welcome,
    Code,
    /// Signed in, and what the account holds hasn't come down yet.
    Fetch,
    Account,
    Onboarding,
    Waking,
    Week,
    Today,
    Session,
    End,
    Settings,
    Subscription,
    Pro,
    History,
    /// The history, at its levels.
    Levels,
    Replay,
}

/// The whole app.
#[component]
pub fn Shell() -> Element {
    let app = App::provide();
    let mut screen = use_signal(|| first_screen(app));
    // the mascot has the whole screen, which is dark in every theme
    let staged = use_memo(move || matches!(screen(), Screen::End | Screen::Replay | Screen::Waking));
    use_ticker(app);
    use_page();
    use_heading(screen);
    use_bars(staged.into());
    let shut = use_memo(move || is_shut(app, screen()));
    use_updates(app, shut.into());
    let mut session = use_signal(String::new);
    let finished = move |()| {
        let done = app.training().peek().session(&session.peek()).is_some();
        screen.set(if done { Screen::End } else { Screen::Today });
    };
    let planned = move |profile: Profile| {
        let plan = Plan::make(&profile);
        app.log(Event::Planned { profile, plan });
        screen.set(Screen::Waking);
    };
    // a session left open goes on: a new plan starts with the next one
    let mut begin = move |condition: Condition| {
        session.set(app.begin(condition));
        screen.set(Screen::Session);
    };
    // the questions can be left only when there is a plan to go back to
    let mut home = move || screen.set(first_screen(app));
    use_effect(move || {
        if app.reopened() > 0 {
            home();
        }
    });
    // an app left in the background goes on for days, and so would a session nobody ended
    use_effect(move || {
        if screen() == Screen::Today && app.now() % 60 == 0 {
            app.end_forgotten();
        }
    });
    let reach = use_reach(app);
    // an account is wanted as soon as the server can be reached, but never in the middle of something
    use_effect(move || {
        if reach() == Reach::There && app.account().read().is_none() && *screen.peek() == Screen::Today {
            screen.set(Screen::Welcome);
        }
    });
    let start = (reach() == Reach::Away).then(|| EventHandler::new(move |()| screen.set(after_account(app))));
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
                Screen::Welcome => rsx! { Welcome { on_in: move |()| home(), start, on_back: app.account().read().is_some().then(|| EventHandler::new(move |()| screen.set(Screen::Account))) } },
                Screen::Code => rsx! { Code { on_kept: move |()| screen.set(after_account(app)) } },
                Screen::Fetch => rsx! { Fetch { on_in: move |()| screen.set(after_account(app)), on_out: move |()| home() } },
                Screen::Account => rsx! { Manage { on_back: move |()| screen.set(Screen::Settings), on_out: move |()| home(), sign_in: move |()| screen.set(Screen::Welcome) } },
                Screen::Onboarding => rsx! { Onboarding { on_done: planned, on_back: leave } },
                Screen::Waking => rsx! { Waking { on_done: move |()| screen.set(Screen::Week) } },
                Screen::Week => rsx! { Week { on_begin: move |()| { kartres_ui_mascot::wake(); begin(Condition::Usual) }, on_later: move |()| screen.set(Screen::Today) } },
                Screen::Today => rsx! { Today { on_begin: begin, history: move |()| screen.set(Screen::History), settings: move |()| screen.set(Screen::Settings) } },
                Screen::Session => rsx! { Session { id: session, on_end: finished } },
                Screen::End => rsx! { SessionEnd { id: session(), on_done: move |()| screen.set(Screen::Today) } },
                Screen::History => rsx! { History { on_back: move |()| screen.set(Screen::Today), on_play: move |id| { kartres_ui_mascot::wake(); session.set(id); screen.set(Screen::Replay) } } },
                Screen::Levels => rsx! { History { at_levels: true, on_back: move |()| screen.set(Screen::Today), on_play: move |id| { kartres_ui_mascot::wake(); session.set(id); screen.set(Screen::Replay) } } },
                Screen::Replay => rsx! { SessionEnd { id: session(), on_done: move |()| screen.set(Screen::Levels) } },
                Screen::Subscription => rsx! { Subscription { on_back: move |()| screen.set(Screen::Settings), on_account: move |()| screen.set(Screen::Welcome) } },
                Screen::Pro => rsx! { Pro { on_back: move |()| screen.set(Screen::Settings), on_saved: move |()| screen.set(Screen::Today) } },
                Screen::Settings => rsx! { Settings { on_back: move |()| screen.set(Screen::Today), replan: move |()| screen.set(Screen::Onboarding), subscription: move |()| screen.set(Screen::Subscription), pro: move |()| screen.set(if app.subscribed() { Screen::Pro } else { Screen::Subscription }), account: move |()| screen.set(if app.account().peek().is_some() { Screen::Account } else { Screen::Welcome }) } },
            }
            // never over the mascot, nor in the middle of a set
            if !staged() && screen() != Screen::Session {
                News {}
            }
        }
    }
}

/// The account comes first, and then its recovery code until it is kept. A device used before without an account goes
/// on: it is asked again once the server can be reached.
fn first_screen(app: App) -> Screen {
    let account = app.account();
    let waits = account.peek().as_ref().map(|held| held.recovery_code.is_some());
    match waits {
        Some(true) => Screen::Code,
        None if app.training().peek().profile.is_none() => Screen::Welcome,
        _ => after_account(app),
    }
}

/// The questions come next, unless there is a plan already, or there may be one that hasn't come down.
fn after_account(app: App) -> Screen {
    if app.is_fetching() {
        Screen::Fetch
    } else if app.training().peek().profile.is_none() {
        Screen::Onboarding
    } else {
        Screen::Today
    }
}

/// Whether Settings can't be reached from `screen`: before signing in, and before there is a plan.
fn is_shut(app: App, screen: Screen) -> bool {
    match screen {
        Screen::Welcome => app.account().read().is_none(),
        Screen::Code | Screen::Fetch => true,
        Screen::Onboarding => app.training().read().profile.is_none(),
        _ => false,
    }
}

/// Whether the server can be reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    Unknown,
    There,
    Away,
}

impl From<bool> for Reach {
    fn from(there: bool) -> Self {
        if there { Self::There } else { Self::Away }
    }
}

/// Seconds between two tries at reaching the server.
const TRY_EVERY_S: i64 = 30;

/// Looks for the server while there is no account.
fn use_reach(app: App) -> Signal<Reach> {
    let mut reach = use_signal(|| Reach::Unknown);
    let turn = use_memo(move || app.account().read().is_none().then(|| app.now() / TRY_EVERY_S));
    use_effect(move || {
        if turn().is_some() {
            spawn(async move {
                let there = Remote::default().offer().await.is_ok();
                reach.set(there.into());
            });
        }
    });
    reach
}

/// What the page itself keeps an eye on. A second tap in the same place, on something else than the first, was meant for
/// the first: without this it would answer a question nobody has read. Another tab that signs in to another account, or
/// out of this one, starts this tab again.
fn use_page() {
    use_hook(|| {
        document::eval(
            r"let last = { at: 0, x: 0, y: 0, on: null };
              addEventListener('click', e => {
                if (e.clientX === 0 && e.clientY === 0) return; // the keyboard
                const on = e.target.closest('button, a, input, label') ?? e.target, now = performance.now();
                const near = Math.hypot(e.clientX - last.x, e.clientY - last.y) < 24;
                if (near && now - last.at < 300 && on !== last.on) { e.stopPropagation(); e.preventDefault(); return; }
                last = { at: now, x: e.clientX, y: e.clientY, on };
              }, true);
              const name = text => { try { return JSON.parse(text)?.username ?? null; } catch { return null; } };
              addEventListener('storage', e => {
                if (e.key === null || (e.key === 'kartres-account' && name(e.oldValue) !== name(e.newValue))) location.reload();
              });",
        );
    });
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
