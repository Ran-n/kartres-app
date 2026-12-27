/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:45.860805
+ Revised: 	2026/12/27 11:41:55.562179
*/

//! The updater at work: when it checks, what it found, and the way from the offer to the restart. The checks and the
//! downloads run on threads of their own.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use dioxus::{core::spawn_forever, prelude::*};
use futures_channel::{mpsc, oneshot};
use futures_util::StreamExt;
use kartres_clock::now_unix;
use kartres_ui_shared::App;
use kartres_updater::{
    Build, Checked, DownloadError, InstallError, Offer, PendingSetup, Progress, Status, UpdateError, Updater,
    hurried_wait, next_check_at,
};
use semver::Version;

use crate::closing;
use crate::memory::Memory;

/// The word `MainActivity.kt` answers when Android wants a permission before it installs.
const ALLOW: &str = "allow";

/// What the updater is doing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Stage {
    Idle,
    Checking,
    Downloading(Version, Option<Progress>),
    /// In place; it starts when this copy closes.
    Ready(Version),
}

/// Something to tell once.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Note {
    /// This start is the first of a new version.
    Updated,
    /// Android has the update, and asks the person.
    Handed,
    /// Android wants a permission first.
    Allow,
    /// The update couldn't be made: the version, its page and why.
    Failed(Version, String, UpdateError),
    /// The installer started on the way out never finished.
    Stopped(PendingSetup),
}

/// The updater's state. Copying it copies the handles.
#[derive(Clone, Copy)]
pub(crate) struct Updates {
    updater: CopyValue<Arc<Updater>>,
    cancel: CopyValue<Arc<AtomicBool>>,
    pub memory: Signal<Memory>,
    pub stage: Signal<Stage>,
    /// The last answer.
    pub found: Signal<Option<Status>>,
    pub note: Signal<Option<Note>>,
    /// The version whose message was hidden, until the next start.
    pub hidden: Signal<Option<Version>>,
    /// This run's last check. One of an earlier run puts nothing off: every start checks.
    last: Signal<Option<Checked>>,
    started_at: i64,
    /// Whether Settings can't be reached from the screen shown.
    pub shut: ReadSignal<bool>,
    /// Whether the check under way is one because the log holds a newer version's records.
    rushing: Signal<bool>,
    /// Whether such a check has been answered in this run.
    rushed: Signal<bool>,
    /// How many of them failed.
    missed: Signal<u32>,
}

/// Starts the updater: call it once, at the app's root. While `shut`, Settings can't be reached, so the message is the
/// only way to update: it comes whatever was chosen there.
pub fn use_updates(app: App, shut: ReadSignal<bool>) {
    let updates = use_context_provider(|| Updates::begin(shut));
    use_effect(move || {
        let now = app.now();
        if app.meets_newer() && updates.may_hurry(now) {
            updates.hurry();
        } else if shut() && updates.is_passed_over() {
            updates.check(None);
        } else if updates.is_due(now) {
            updates.check(updates.memory.peek().skipped.clone().filter(|_| !shut()));
        }
    });
}

impl Updates {
    pub fn get() -> Self {
        use_context()
    }

    fn begin(shut: ReadSignal<bool>) -> Self {
        let updater = Arc::new(Updater::of_this_copy());
        let mut memory = Memory::read();
        let is_new = memory.runs(updater.version());
        memory.save();
        let stopped = updater.stopped_setup().map(Note::Stopped);
        let tidier = updater.clone();
        if let Err(err) = named("kartres-update-tidy").spawn(move || tidier.tidy()) {
            tracing::warn!(%err, "nothing tidied");
        }
        Self {
            updater: CopyValue::new(updater),
            cancel: CopyValue::default(),
            memory: Signal::new(memory),
            stage: Signal::new(Stage::Idle),
            found: Signal::new(None),
            note: Signal::new(stopped.or(is_new.then_some(Note::Updated))),
            hidden: Signal::new(None),
            last: Signal::new(None),
            started_at: now_unix(),
            shut,
            rushing: Signal::new(false),
            rushed: Signal::new(false),
            missed: Signal::new(0),
        }
    }

    /// Whether this copy updates itself.
    pub fn is_release(&self) -> bool {
        self.updater.peek().build() != Build::Source
    }

    /// The version running.
    pub fn version(&self) -> Version {
        self.updater.peek().version().clone()
    }

    /// The new version on offer.
    pub fn offer(&self) -> Option<Offer> {
        match &*self.found.read() {
            Some(Status::Available(offer)) => Some((**offer).clone()),
            _ => None,
        }
    }

    fn is_due(&self, now: i64) -> bool {
        let is_wanted = self.memory.peek().automatic || *self.shut.peek();
        is_wanted && now >= next_check_at(self.started_at, *self.last.peek(), now)
    }

    /// Whether the last answer was a version the person passed over.
    fn is_passed_over(&self) -> bool {
        matches!(*self.found.peek(), Some(Status::Skipped(_)))
    }

    /// Whether to check at once for the version that wrote the newer records: until a check is answered, and later each
    /// time one fails.
    fn may_hurry(&self, now: i64) -> bool {
        let waits = match *self.last.peek() {
            Some(Checked::Unsettled(at)) => now < at.min(now).saturating_add(hurried_wait(*self.missed.peek())),
            _ => false,
        };
        let is_free = *self.stage.peek() == Stage::Idle && self.is_release();
        is_free && !waits && !*self.rushed.peek()
    }

    /// A newer version wrote part of the log: only an update can show it, so nothing waits and nothing is passed over.
    fn hurry(mut self) {
        self.rushing.set(true);
        self.hidden.set(None);
        self.check(None);
    }

    /// Asks both forges, unless something is under way.
    pub fn check(mut self, skipped: Option<Version>) {
        if !self.is_release() || *self.stage.peek() != Stage::Idle {
            return;
        }
        self.stage.set(Stage::Checking);
        let updater = self.updater.peek().clone();
        spawn_forever(async move {
            let (done, answer) = oneshot::channel();
            let started = named("kartres-update").spawn(move || {
                // nobody waits for it once the app closes
                drop(done.send(updater.check(skipped.as_ref())));
            });
            if let Err(err) = started {
                tracing::error!(%err, "the check could not be started");
            }
            // a thread that died answers nothing: that is a failed check
            self.answered(answer.await.unwrap_or(Status::Failed(Vec::new())));
        });
    }

    fn answered(mut self, status: Status) {
        // an update told meanwhile goes on
        if *self.stage.peek() == Stage::Checking {
            self.stage.set(Stage::Idle);
        }
        let now = now_unix();
        let failed = matches!(status, Status::Failed(_));
        if self.rushing.replace(false) {
            self.rushed.set(!failed);
            self.missed += u32::from(failed);
        }
        // a release still without this system's file may be half way up: asked again as after a failure
        let is_settled = !failed && !matches!(status, Status::NoBuild(_));
        self.last.set(Some(if is_settled {
            Checked::Answered(now)
        } else {
            Checked::Unsettled(now)
        }));
        if failed {
            // an offer already known stays: it is still there
            if self.offer().is_some() {
                return;
            }
        } else {
            let newest = match &status {
                Status::Available(offer) => Some(offer.release.version.clone()),
                Status::NoBuild(version) | Status::Skipped(version) => Some(version.clone()),
                Status::SourceBuild | Status::UpToDate | Status::Failed(_) => None,
            };
            self.remember(|memory| {
                memory.checked_at = Some(now);
                memory.newest = newest;
            });
        }
        self.found.set(Some(status));
    }

    /// Changes what the device remembers.
    pub fn remember(mut self, change: impl FnOnce(&mut Memory)) {
        change(&mut self.memory.write());
        self.memory.peek().save();
    }

    /// Passes over the version on offer, until there is a newer one.
    pub fn skip(mut self) {
        if let Some(offer) = self.offer() {
            let version = offer.release.version;
            self.remember(|memory| memory.skipped = Some(version.clone()));
            self.found.set(Some(Status::Skipped(version)));
        }
    }

    /// Offers the version passed over again.
    pub fn unskip(self) {
        self.remember(|memory| memory.skipped = None);
        self.check(None);
    }

    /// Stops the download.
    pub fn stop(&self) {
        self.cancel.peek().store(true, Ordering::SeqCst);
    }

    /// Downloads the version on offer and puts it in place, then starts it; in the middle of a workout it waits.
    pub fn update(mut self, app: App) {
        let is_free = matches!(*self.stage.peek(), Stage::Idle | Stage::Checking);
        let Some(offer) = self.offer().filter(|_| is_free) else {
            return;
        };
        let version = offer.release.version.clone();
        self.note.set(None);
        self.stage.set(Stage::Downloading(version.clone(), None));
        spawn_forever(async move {
            let made = self.fetch(offer.clone()).await;
            self.stage.set(Stage::Idle);
            match made {
                Ok(()) if cfg!(target_os = "android") => self.hand_over(version, offer.release.page).await,
                Ok(()) => self.put_in_place(version, app),
                Err(
                    UpdateError::Download(DownloadError::Cancelled) | UpdateError::Install(InstallError::Cancelled),
                ) => {}
                Err(UpdateError::Install(InstallError::Replace(why))) if why == ALLOW => {
                    self.note.set(Some(Note::Allow));
                }
                Err(err) => self.note.set(Some(Note::Failed(version, offer.release.page, err))),
            }
        });
    }

    /// Android has the update and asks the person: waits for what comes of it. A success ends this process.
    async fn hand_over(mut self, version: Version, page: String) {
        self.note.set(Some(Note::Handed));
        let updater = self.updater.peek().clone();
        let (done, result) = oneshot::channel();
        // nobody waits for it once the app closes
        let started = named("kartres-update-answer").spawn(move || drop(done.send(updater.outcome())));
        if let Err(err) = started {
            tracing::error!(%err, "Android's answer can't be waited for");
            return;
        }
        match result.await {
            Ok(Err(InstallError::Cancelled)) if *self.note.peek() == Some(Note::Handed) => self.note.set(None),
            Ok(Ok(()) | Err(InstallError::Cancelled)) | Err(_) => {}
            Ok(Err(err)) => self.note.set(Some(Note::Failed(version, page, err.into()))),
        }
    }

    fn put_in_place(mut self, version: Version, app: App) {
        closing::starts_next(self.updater.peek().clone());
        self.stage.set(Stage::Ready(version));
        if app.training().peek().live().is_none() {
            closing::restart();
        }
    }

    async fn fetch(mut self, offer: Offer) -> Result<(), UpdateError> {
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel.set(cancel.clone());
        let updater = self.updater.peek().clone();
        let (tell, mut steps) = mpsc::unbounded();
        let (done, result) = oneshot::channel();
        let version = offer.release.version.clone();
        let stop = cancel.clone();
        let thread = named("kartres-update-download").spawn(move || {
            // the app is closing when nobody listens; the cancel flag stops the work then
            let mut progress = |step| drop(tell.unbounded_send(step));
            drop(done.send(updater.update(&offer, &stop, &mut progress)));
        });
        match thread {
            Ok(thread) => closing::downloads(cancel, thread),
            Err(err) => return Err(DownloadError::Disk(err.to_string()).into()),
        }
        while let Some(step) = steps.next().await {
            self.stage.set(Stage::Downloading(version.clone(), Some(step)));
        }
        result.await.unwrap_or(Err(DownloadError::Interrupted.into()))
    }
}

fn named(name: &str) -> std::thread::Builder {
    std::thread::Builder::new().name(name.to_owned())
}
