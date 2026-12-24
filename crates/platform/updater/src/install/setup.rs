/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 17:10:49.010956
+ Revised: 	2026/12/24 23:01:49.188042
*/

//! An installed copy updates through its installer, so the shortcuts, the uninstaller and the
//! installed-app record are renewed with the program. The verified setup is kept until the app
//! closes, then run without a window; it waits for this copy to end, installs, and reopens the app
//! as a window (Kartres has no tray, so there is no other way to come back).
//! A note left beside it says a setup was started: the setup deletes it when it finishes, so a
//! note still there at the next start means the setup stopped part-way.

use std::path::{Path, PathBuf};

use kartres_desktop::InstalledFor;
use semver::Version;

/// Every setup run with no window and no question: an error ends it instead of asking.
const SILENT: [&str; 3] = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"];

/// How long the setup waits for the closing copy to end, in seconds. It ends in a second or two;
/// past this the setup stops, changing nothing, and reopens the app.
const QUIT_WAIT_SECONDS: u32 = 60;

/// What the setup does about the copy that is running in the folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunningCopy {
    /// It is closing to update: wait for it to end by itself.
    WaitForItToQuit,
    /// It stays open: close it the way any reinstall does.
    CloseIt,
}

/// One silent run of the setup.
#[derive(Debug, Clone, Copy)]
pub struct SetupRun<'a> {
    /// The folder the installed copy is in: the setup installs there, whatever it remembers.
    pub folder: &'a Path,
    /// Whom that copy is for, said outright so that it never becomes a second one of the other kind.
    pub whose: InstalledFor,
    /// Setup's own log, kept for a failure.
    pub log: &'a Path,
    /// The note a setup for one user deletes when it finishes. One for all users is an administrator's and touches
    /// nothing of the person's: the app removes the note when it finds itself at the new version.
    pub note: &'a Path,
    /// The person's account, `COMPUTER\\name`: a setup for all users opens the app again only when it runs as them, and
    /// not as another account whose password was given.
    pub account: &'a str,
    /// What the setup does about the copy running in the folder.
    pub running: RunningCopy,
}

impl SetupRun<'_> {
    /// The setup's command line. `/WAITQUIT` makes it wait for the running copy to end before it
    /// replaces anything. The setup always reopens the app as a window when it ends, finished or not.
    #[must_use]
    pub fn arguments(&self) -> Vec<String> {
        let mut arguments: Vec<String> = SILENT.iter().map(|flag| (*flag).to_owned()).collect();
        arguments.push(match self.whose {
            InstalledFor::AllUsers => "/ALLUSERS".to_owned(),
            InstalledFor::OneUser => "/CURRENTUSER".to_owned(),
        });
        arguments.push(format!("/DIR={}", self.folder.display()));
        arguments.push(format!("/LOG={}", self.log.display()));
        arguments.push(match self.whose {
            InstalledFor::AllUsers => format!("/REOPEN={}", self.account),
            InstalledFor::OneUser => format!("/PENDING={}", self.note.display()),
        });
        if self.running == RunningCopy::WaitForItToQuit {
            arguments.push(format!("/WAITQUIT={QUIT_WAIT_SECONDS}"));
        }
        arguments
    }
}

/// The note's name in the download folder. Not a download's name, so the age-based clean-up
/// leaves it: it is read and deleted at the next start.
pub const PENDING_NOTE: &str = "kartres-setup-pending.txt";

/// What the note says: which version the setup was installing, its release page, its log, and the
/// setup's process id once it has started (a fourth line, written after the start).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingSetup {
    /// The version the setup is installing.
    pub version: Version,
    /// The release page the version was offered from.
    pub page: String,
    /// Where the setup writes its log.
    pub log: PathBuf,
    /// The setup's process id, once it has started.
    pub pid: Option<u32>,
}

impl PendingSetup {
    /// One line each: version, page, log, and the process id when there is one.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut text = format!("{}\n{}\n{}\n", self.version, self.page, self.log.display());
        if let Some(pid) = self.pid {
            text.push_str(&pid.to_string());
            text.push('\n');
        }
        text
    }

    /// The note read back; `None` for anything else, which the caller logs and deletes.
    pub fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines().map(str::trim);
        let version = Version::parse(lines.next()?).ok()?;
        let page = lines.next().filter(|page| page.starts_with("https://"))?.to_owned();
        let log = PathBuf::from(lines.next().filter(|log| !log.is_empty())?);
        // A process id that doesn't read as a number is no id at all; the rest of the note still counts.
        let pid = lines.next().and_then(|line| line.parse().ok());
        Some(Self {
            version,
            page,
            log,
            pid,
        })
    }
}

/// The setup's download name in the download folder; downloads' age-based clean-up removes it later.
#[must_use]
pub fn staged_setup_name(version: &Version) -> String {
    format!("{}setup-{version}.exe", super::DOWNLOAD_PREFIX)
}

/// The log's name for a copy for all users, beside the program: only an administrator can write there, or lead a write
/// elsewhere. The installer's script removes it with the app.
pub const ALL_USERS_LOG: &str = "kartres-setup.log";

/// Its log's name, beside it.
#[must_use]
pub fn setup_log_name(version: &Version) -> String {
    format!("{}setup-{version}.log", super::DOWNLOAD_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setup_runs_silent_into_the_running_folder_and_waits_for_the_copy() {
        let run = SetupRun {
            folder: Path::new(r"C:\Users\x\AppData\Local\Programs\kartres"),
            whose: InstalledFor::OneUser,
            log: Path::new(r"C:\cache\updates\setup.log"),
            note: Path::new(r"C:\cache\updates\kartres-setup-pending.txt"),
            account: r"PC\Ada",
            running: RunningCopy::WaitForItToQuit,
        };
        assert_eq!(
            run.arguments(),
            [
                "/VERYSILENT",
                "/SUPPRESSMSGBOXES",
                "/NORESTART",
                "/CURRENTUSER",
                r"/DIR=C:\Users\x\AppData\Local\Programs\kartres",
                r"/LOG=C:\cache\updates\setup.log",
                r"/PENDING=C:\cache\updates\kartres-setup-pending.txt",
                "/WAITQUIT=60",
            ]
        );
        let other = SetupRun {
            running: RunningCopy::CloseIt,
            whose: InstalledFor::AllUsers,
            ..run
        }
        .arguments();
        assert!(other.contains(&"/ALLUSERS".to_owned()), "{other:?}");
        assert!(other.contains(&r"/REOPEN=PC\Ada".to_owned()), "{other:?}");
        assert!(
            !other.iter().any(|argument| argument.starts_with("/PENDING")),
            "an administrator was sent to the person's note: {other:?}"
        );
        assert!(
            !other.iter().any(|argument| argument.starts_with("/WAITQUIT")),
            "{other:?}"
        );
    }

    #[test]
    fn the_note_reads_back_what_was_written() {
        let note = PendingSetup {
            version: Version::parse("1.2.0").unwrap(),
            page: "https://github.com/Ran-n/kartres-app/releases/tag/v1.2.0".to_owned(),
            log: PathBuf::from(r"C:\cache\updates\kartres-update-setup-1.2.0.log"),
            pid: None,
        };
        assert_eq!(PendingSetup::parse(&note.to_text()), Some(note.clone()));
        assert_eq!(
            PendingSetup::parse(&note.to_text().replace('\n', "\r\n")),
            Some(note.clone())
        );
        let started = PendingSetup {
            pid: Some(4242),
            ..note
        };
        assert_eq!(PendingSetup::parse(&started.to_text()), Some(started));
    }

    #[test]
    fn a_damaged_note_is_not_read() {
        for text in [
            "",
            "1.2.0",
            "not a version\nhttps://x\nlog",
            "1.2.0\nhttp://plain\nlog",
            "1.2.0\nhttps://x\n",
        ] {
            assert_eq!(PendingSetup::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn the_setup_and_its_log_are_cleaned_like_downloads() {
        let version = Version::parse("1.2.0").unwrap();
        assert_eq!(staged_setup_name(&version), "kartres-update-setup-1.2.0.exe");
        assert_eq!(setup_log_name(&version), "kartres-update-setup-1.2.0.log");
        assert!(!PENDING_NOTE.starts_with(super::super::DOWNLOAD_PREFIX));
    }
}
