/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.204010
+ Revised: 	2026/12/23 18:24:10.809615
*/

//! The app's state: what the log adds up to, the settings and the time. Screens read it freely and change it only
//! through [`App::log`] and [`App::set_prefs`], which also keep the change on the device.

use crate::account::Held;
use crate::{Prefs, Sync, Theme};
use dioxus::prelude::*;
use kartres_clock::now_unix;
use kartres_i18n::{Lang, Strings};
use kartres_storage::{Store, StoreError, new_record};
use kartres_training::Move;
use kartres_workout::{Condition, Day, Event, Journal, Training};

/// The handles every screen gets from the context. Copying it copies the handles, not the state.
#[derive(Clone, Copy, PartialEq)]
pub struct App {
    pub(crate) journal: Signal<Journal>,
    training: ReadSignal<Training>,
    pub(crate) prefs: Signal<Prefs>,
    pub(crate) account: Signal<Option<Held>>,
    pub(crate) sync: Signal<Sync>,
    pub(crate) store: Signal<Option<Store>>,
    now: Signal<i64>,
    /// Whether the last thing done could not be kept on the device.
    pub unsaved: Signal<bool>,
}

impl App {
    /// Opens the store, reads what it holds, and provides the state to every component below. Call it once, at the
    /// root.
    #[must_use]
    pub fn provide() -> Self {
        use_context_provider(|| {
            let Opened {
                store,
                journal,
                account,
                prefs,
            } = open().unwrap_or_else(|err| {
                tracing::error!(%err, "the store could not be opened");
                Opened::default()
            });
            let journal = Signal::new(journal);
            let app = Self {
                unsaved: Signal::new(store.is_none()),
                store: Signal::new(store),
                journal,
                training: journal.map(Journal::training).into(),
                prefs: Signal::new(prefs),
                account: Signal::new(account),
                sync: Signal::default(),
                now: Signal::new(now_unix()),
            };
            app.end_forgotten();
            app.send();
            app
        })
    }

    /// The state, from any component under the root.
    #[must_use]
    pub fn get() -> Self {
        use_context()
    }

    /// What the log adds up to.
    #[must_use]
    pub fn training(&self) -> ReadSignal<Training> {
        self.training
    }

    /// Whether a newer version of the app wrote part of the log.
    #[must_use]
    pub fn meets_newer(&self) -> bool {
        self.journal.read().newer()
    }

    /// The settings.
    #[must_use]
    pub fn prefs(&self) -> ReadSignal<Prefs> {
        self.prefs.into()
    }

    /// The time in Unix seconds. A component that reads it is drawn again every second.
    #[must_use]
    pub fn now(&self) -> i64 {
        *self.now.read()
    }

    /// The language shown.
    #[must_use]
    pub fn lang(&self) -> Lang {
        self.prefs.read().language()
    }

    /// Its texts.
    #[must_use]
    pub fn strings(&self) -> &'static Strings {
        self.lang().strings()
    }

    /// Moves the time on. The shell's ticker calls it.
    pub fn tick(mut self) {
        let now = now_unix();
        if *self.now.peek() != now {
            self.now.set(now);
            self.sync_in_time(now);
        }
    }

    /// Adds `event` to the log, now. The state moves on even when the device can't keep it, so a workout is never
    /// stopped; `unsaved` then tells the person.
    pub fn log(self, event: Event) {
        let at = self.journal.peek().moment(&event, now_unix());
        self.log_at(at, event);
    }

    fn log_at(mut self, at: i64, event: Event) -> String {
        let record = new_record(at, event);
        let id = record.id.clone();
        let alone = !matches!(record.event, Event::Set { .. } | Event::Known { .. });
        self.keep(|store| store.append(&record));
        self.journal.write().add([record]);
        self.tick();
        // a set waits for its session's end: nothing talks to the network in the middle of a workout
        if alone && self.token().is_some() {
            self.send();
        }
        id
    }

    /// The session under way, or a new one of `day`: its id.
    #[must_use]
    pub fn begin(self, day: Day, condition: Condition) -> String {
        let open = self.training.peek().live().map(|live| live.id.clone());
        open.unwrap_or_else(|| self.log_at(now_unix(), Event::Started { day, condition }))
    }

    /// Ends a session. One that adapted moves the plan on to harder main lifts.
    pub fn end(self, session: &str) {
        self.log(Event::Ended {
            session: session.into(),
        });
        self.move_on(session);
    }

    fn move_on(self, session: &str) {
        let next = {
            let training = self.training.peek();
            let adapted = training.session(session).is_some_and(|s| s.movement == Move::Adapted);
            let profile = training.profile.clone().filter(|_| adapted);
            profile.and_then(|profile| Some((training.plan.harder(&profile)?, profile)))
        };
        if let Some((plan, profile)) = next {
            self.log(Event::Planned { profile, plan });
        }
    }

    /// Ends the sessions the person left open and forgot, at the moment they really ended.
    fn end_forgotten(self) {
        let forgotten = self.training.peek().forgotten(now_unix());
        for (session, at) in forgotten {
            self.log_at(
                at,
                Event::Ended {
                    session: session.clone(),
                },
            );
            self.move_on(&session);
        }
    }

    /// Changes the settings.
    pub fn set_prefs(mut self, change: impl FnOnce(&mut Prefs)) {
        change(&mut self.prefs.write());
        self.save_prefs();
        if self.account.peek().is_some() {
            self.change_account(|held| held.changed = true);
            self.send();
        }
    }

    pub(crate) fn save_prefs(mut self) {
        let text = serde_json::to_string(&*self.prefs.peek()).unwrap_or_default();
        self.keep(|store| store.save_settings(&text));
    }

    /// Writes to the device; answers whether it could.
    pub(crate) fn keep(&mut self, write: impl FnOnce(&Store) -> Result<(), StoreError>) -> bool {
        let kept = match self.store.peek().as_ref() {
            Some(store) => write(store)
                .inspect_err(|err| tracing::error!(%err, "could not be kept"))
                .is_ok(),
            None => false,
        };
        if *self.unsaved.peek() == kept {
            self.unsaved.set(!kept);
        }
        kept
    }
}

/// What the device holds.
#[derive(Default)]
struct Opened {
    store: Option<Store>,
    journal: Journal,
    account: Option<Held>,
    prefs: Prefs,
}

/// The theme this device was left in, for what shows before the app does.
#[must_use]
pub fn last_theme() -> Theme {
    let settings = Store::open().and_then(|store| store.settings());
    settings
        .ok()
        .flatten()
        .map_or_else(Theme::default, |text| Prefs::parse(&text).theme)
}

fn open() -> Result<Opened, StoreError> {
    let store = Store::open()?;
    let records = store.records()?;
    tracing::info!(records = records.len(), "the journal is read");
    let account = store.account()?.and_then(|text| {
        serde_json::from_str(&text)
            .inspect_err(|err| tracing::error!(%err, "the account could not be read: sign in again"))
            .ok()
    });
    let prefs = store
        .settings()?
        .map_or_else(Prefs::default, |text| Prefs::parse(&text));
    Ok(Opened {
        journal: Journal::new(records),
        store: Some(store),
        account,
        prefs,
    })
}
