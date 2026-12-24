/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:20.153709
+ Revised: 	2026/12/24 18:58:19.300042
*/

//! An installed copy updates through its installer, so the shortcuts, the uninstaller and the
//! installed-app record are renewed with the program. The verified setup is kept until the app
//! closes, then run without a window: it waits for this copy to end, installs, and reopens the app
//! as a window. A note beside it says a setup started and carries the setup's
//! process id; the setup deletes the note when it finishes, so a note still there at the next start
//! means it stopped part-way, unless its process is still running. A copy installed for all users needs an
//! administrator: Windows asks as this copy closes, and after a no this version opens again.

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::{
    InstallError, PENDING_NOTE, PendingSetup, Replacer, RunningCopy, SetupRun, Staged, copy_has_hash, setup_log_name,
    staged_setup_name,
};
use kartres_desktop::{InstalledFor, copy_fresh, create_fresh, launch_detached_pid, launch_elevated_pid};
use semver::Version;

pub use note::failed_setup;
use note::{discard_note, note_pid};

mod note;

const LOG: &str = "kartres::update";

/// A setup kept for the restart.
#[derive(Debug, Clone)]
struct Kept {
    path: PathBuf,
    blake3: String,
    version: Version,
    page: String,
}

impl Staged for Kept {
    fn path(&self) -> &Path {
        &self.path
    }

    fn blake3(&self) -> &str {
        &self.blake3
    }

    fn release(&self) -> Option<(&Version, &str)> {
        Some((&self.version, &self.page))
    }
}

/// The installed copy's way to update: keeps the verified setup, then starts it when the app closes.
pub struct RunSetup {
    /// The folder the installed program is in.
    folder: PathBuf,
    whose: InstalledFor,
    /// The download folder, where the setup, its log and the note are kept.
    updates: PathBuf,
    kept: Mutex<Option<Kept>>,
}

impl RunSetup {
    pub fn new(folder: PathBuf, whose: InstalledFor, updates: PathBuf) -> Self {
        Self {
            folder,
            whose,
            updates,
            kept: Mutex::new(None),
        }
    }

    fn kept(&self) -> Option<Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Starts the kept setup: checked again first (the folder is the user's), its note written before
    /// it runs, and the note removed again if it never starts.
    fn start(&self, running: RunningCopy) -> io::Result<()> {
        let kept = self.kept().ok_or_else(|| io::Error::other("no setup is kept"))?;
        // held from the check until it runs: what the person agrees to is the file that was checked
        let _held = hold(&kept.path)?;
        copy_has_hash(&kept.path, &kept.blake3)?;
        let log = self.updates.join(setup_log_name(&kept.version));
        let note = self.updates.join(PENDING_NOTE);
        let pending = PendingSetup {
            version: kept.version.clone(),
            page: kept.page.clone(),
            log: log.clone(),
            pid: None,
        };
        let written = create_fresh(&note).and_then(|mut file| file.write_all(pending.to_text().as_bytes()));
        if let Err(error) = written {
            discard_note(&note);
            return Err(error);
        }
        let run = SetupRun {
            folder: &self.folder,
            whose: self.whose,
            log: &log,
            note: &note,
            running,
        };
        tracing::info!(target: LOG, "starting the installer for {}", kept.version);
        let launch = match self.whose {
            InstalledFor::AllUsers => launch_elevated_pid,
            InstalledFor::OneUser => launch_detached_pid,
        };
        let pid = launch(&kept.path, &run.arguments()).inspect_err(|_| discard_note(&note))?;
        note_pid(&note, &pending, pid);
        Ok(())
    }

    /// Tells the next start that the kept setup never ran, as if it had stopped: its note, and why in its log.
    fn leave_word(&self, error: &io::Error) {
        let Some(kept) = self.kept() else { return };
        let log = self.updates.join(setup_log_name(&kept.version));
        let pending = PendingSetup {
            version: kept.version,
            page: kept.page,
            log: log.clone(),
            pid: None,
        };
        let said = create_fresh(&log)
            .and_then(|mut file| writeln!(file, "The installer could not be started: {error}"))
            .and_then(|()| create_fresh(&self.updates.join(PENDING_NOTE)))
            .and_then(|mut file| file.write_all(pending.to_text().as_bytes()));
        if let Err(error) = said {
            tracing::warn!(target: LOG, "the failed start couldn't be noted: {error}");
        }
    }
}

impl Replacer for RunSetup {
    /// Keeps a copy of the verified setup under its download name, checked against the signed hash.
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError> {
        let failed = |error: io::Error| InstallError::Replace(error.to_string());
        let (version, page) = file
            .release()
            .ok_or_else(|| InstallError::Replace("not a release's setup".to_owned()))?;
        let path = self.updates.join(staged_setup_name(version));
        copy_fresh(file.path(), &path).map_err(failed)?;
        copy_has_hash(&path, file.blake3()).map_err(failed)?;
        let kept = Kept {
            path,
            blake3: file.blake3().to_owned(),
            version: version.clone(),
            page: page.to_owned(),
        };
        *self.kept.lock().unwrap_or_else(PoisonError::into_inner) = Some(kept);
        tracing::info!(target: LOG, "installer kept for the restart: {version}");
        Ok(())
    }

    /// The setup closes this copy's wait, installs and reopens the app.
    fn restart(&self, _program: &Path, _arguments: &[String]) -> io::Result<()> {
        self.start(RunningCopy::WaitForItToQuit)
            .inspect_err(|error| self.leave_word(error))
    }

    fn installs_on_restart(&self) -> bool {
        true
    }
}

/// The file opened so that, on Windows, nobody can write over it, rename it or delete it until it is closed.
fn hold(path: &Path) -> io::Result<File> {
    let mut options = File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 1;
        options.share_mode(FILE_SHARE_READ);
    }
    options.open(path)
}

#[cfg(test)]
mod tests;
