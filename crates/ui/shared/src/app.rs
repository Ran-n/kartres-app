/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.204010
+ Revised: 	2026/12/24 13:47:23.065187
*/

//! The app's state: what the log adds up to, the settings and the time. Screens read it freely and change it only
//! through [`App::log`] and [`App::set_prefs`], which also keep the change on the device.

use crate::account::{Held, Settled};
use crate::{Prefs, Sync};
use dioxus::prelude::*;
use kartres_clock::now_unix;
use kartres_i18n::{Lang, Strings};
use kartres_storage::{Store, StoreError, new_record};
use kartres_training::Move;
use kartres_workout::{Condition, Event, Journal, Record, Training};

/// The handles every screen gets from the context. Copying it copies the handles, not the state.
#[derive(Clone, Copy, PartialEq)]
pub struct App {
    pub(crate) journal: Signal<Journal>,
    training: ReadSignal<Training>,
    pub(crate) prefs: Signal<Prefs>,
    pub(crate) account: Signal<Option<Held>>,
    pub(crate) sync: Signal<Sync>,
    pub(crate) device: Signal<Device>,
    now: Signal<i64>,
    /// Whether the last thing done could not be kept on the device.
    pub unsaved: Signal<bool>,
}

/// The device's side of the state, which no screen shows.
#[derive(Default)]
pub(crate) struct Device {
    pub store: Option<Store>,
    /// The records made here that the store could not keep yet, oldest first.
    pub unkept: Vec<Record>,
    /// When the last round of syncing began.
    pub synced_at: i64,
    /// Whether the store holds the account as it is here.
    pub is_account_kept: bool,
}

/// How often the state was read again because another window changed the account.
static REOPENED: GlobalSignal<u32> = Signal::global(|| 0);
/// Seconds between two looks at whether another window did.
const LOOK_EVERY_S: i64 = 5;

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
                device: Signal::new(Device {
                    is_account_kept: store.is_some(),
                    store,
                    ..Device::default()
                }),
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
            if now % LOOK_EVERY_S == 0 {
                self.settle();
            }
            if !self.device.peek().unkept.is_empty() {
                self.keep_records();
            }
            self.sync_in_time(now);
        }
    }

    /// Reads everything again: another window signed in, out or to another account, and what was here is no longer the
    /// device's. The shell then starts over.
    pub(crate) fn reopen(mut self) {
        match open() {
            Ok(opened) => {
                tracing::info!("another window changed the account");
                self.device.set(Device {
                    is_account_kept: opened.store.is_some(),
                    store: opened.store,
                    ..Device::default()
                });
                self.account.set(opened.account);
                self.journal.set(opened.journal);
                self.prefs.set(opened.prefs);
                *REOPENED.write() += 1;
            }
            Err(err) => tracing::error!(%err, "the store could not be read again"),
        }
    }

    /// Changes whenever the state was read again from the device.
    #[must_use]
    pub fn reopened(&self) -> u32 {
        REOPENED()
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
        if self.settle() == Settled::Reopened {
            return id;
        }
        let alone = !matches!(record.event, Event::Set { .. } | Event::Known { .. });
        self.device.write().unkept.push(record.clone());
        self.keep_records();
        self.journal.write().add([record]);
        self.tick();
        // a set waits for its session's end: nothing talks to the network in the middle of a workout
        if alone && self.token().is_some() {
            self.send();
        }
        id
    }

    /// The session under way, or a new one of the day that is next: its id.
    #[must_use]
    pub fn begin(self, condition: Condition) -> String {
        self.end_forgotten();
        let open = self.training.peek().live().map(|live| live.id.clone());
        let day = self.training.peek().next_day;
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
    pub fn end_forgotten(self) {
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
        self.prefs.write().change(change);
        self.save_prefs();
        if self.account.peek().is_some() {
            self.change_account(|held| held.changed = true);
            self.send();
        }
    }

    pub(crate) fn save_prefs(mut self) {
        let text = self.prefs.peek().document().to_string();
        self.keep(|store| store.save_settings(&text));
    }

    /// Writes to the device; answers whether it could.
    pub(crate) fn keep(&mut self, write: impl FnOnce(&Store) -> Result<(), StoreError>) -> bool {
        let kept = match self.device.peek().store.as_ref() {
            Some(store) => write(store)
                .inspect_err(|err| tracing::error!(%err, "could not be kept"))
                .is_ok(),
            None => false,
        };
        change_to(&mut self.unsaved, !kept || !self.device.peek().unkept.is_empty());
        kept
    }

    /// Writes the records waiting for the device, in their order, up to one it refuses: that one is tried again every
    /// second, because a session without its start would be lost whole.
    fn keep_records(mut self) {
        let waiting = self.device.peek().unkept.clone();
        let store = self.device.peek().store.clone();
        let refused = store.map_or(Some(0), |store| {
            waiting.iter().position(|record| {
                let kept = store.append(record);
                kept.inspect_err(|err| tracing::error!(%err, "a record could not be kept"))
                    .is_err()
            })
        });
        let kept = refused.unwrap_or(waiting.len());
        if kept > 0 {
            self.device.write().unkept.drain(..kept);
        }
        change_to(&mut self.unsaved, refused.is_some());
    }
}

/// Sets a signal only when it changes, so nothing is drawn again for the same value.
fn change_to<T: PartialEq + 'static>(signal: &mut Signal<T>, value: T) {
    if *signal.peek() != value {
        signal.set(value);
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

/// The settings this device was left with, for what shows before the app does.
#[must_use]
pub fn last_prefs() -> Prefs {
    let settings = Store::open().and_then(|store| store.settings());
    settings
        .ok()
        .flatten()
        .map_or_else(Prefs::default, |text| Prefs::parse(&text))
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
