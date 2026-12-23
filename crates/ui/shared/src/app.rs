/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:43.204010
+ Revised: 	2026/12/23 07:49:43.204010
*/

//! The app's state: what the log adds up to, the settings and the time. Screens read it freely and change it only
//! through [`App::log`] and [`App::set_prefs`], which also keep the change on the device.

use crate::Prefs;
use dioxus::prelude::*;
use kartres_clock::now_unix;
use kartres_i18n::{Lang, Strings};
use kartres_storage::{Store, StoreError, new_record};
use kartres_workout::{Event, Training};

/// The handles every screen gets from the context. Copying it copies the handles, not the state.
#[derive(Clone, Copy, PartialEq)]
pub struct App {
    training: Signal<Training>,
    prefs: Signal<Prefs>,
    store: Signal<Option<Store>>,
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
            let (store, training, prefs) = open().unwrap_or_else(|err| {
                tracing::error!(%err, "the store could not be opened");
                (None, Training::default(), Prefs::default())
            });
            Self {
                unsaved: Signal::new(store.is_none()),
                store: Signal::new(store),
                training: Signal::new(training),
                prefs: Signal::new(prefs),
                now: Signal::new(now_unix()),
            }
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
        self.training.into()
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
        self.now.set(now_unix());
    }

    /// Adds `event` to the log, now. The state moves on even when the device can't keep it, so a workout is never
    /// stopped; `unsaved` then tells the person.
    pub fn log(mut self, event: Event) {
        let record = new_record(now_unix(), event);
        self.keep(|store| store.append(&record));
        self.training.write().apply(&record);
        self.tick();
    }

    /// Changes the settings.
    pub fn set_prefs(mut self, change: impl FnOnce(&mut Prefs)) {
        change(&mut self.prefs.write());
        let text = serde_json::to_string(&*self.prefs.peek()).unwrap_or_default();
        self.keep(|store| store.save_settings(&text));
    }

    fn keep(&mut self, write: impl FnOnce(&Store) -> Result<(), StoreError>) {
        let kept = match self.store.peek().as_ref() {
            Some(store) => write(store)
                .inspect_err(|err| tracing::error!(%err, "could not be kept"))
                .is_ok(),
            None => false,
        };
        self.unsaved.set(!kept);
    }
}

fn open() -> Result<(Option<Store>, Training, Prefs), StoreError> {
    let store = Store::open()?;
    let records = store.records()?;
    let prefs = store
        .settings()?
        .map_or_else(Prefs::default, |text| Prefs::parse(&text));
    tracing::info!(records = records.len(), "the journal is read");
    Ok((Some(store), Training::replay(&records), prefs))
}
