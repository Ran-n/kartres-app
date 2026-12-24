/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:12:02.391718
+ Revised: 	2026/12/24 18:58:19.355858
*/

use crate::signature::hashes::digest;

use super::*;

struct Downloaded {
    path: PathBuf,
    blake3: String,
    version: Version,
}

impl Staged for Downloaded {
    fn path(&self) -> &Path {
        &self.path
    }

    fn blake3(&self) -> &str {
        &self.blake3
    }

    fn release(&self) -> Option<(&Version, &str)> {
        Some((&self.version, "https://example.invalid/v1.2.0"))
    }
}

fn downloaded(folder: &Path, bytes: &[u8]) -> Downloaded {
    let path = folder.join("kartres-update-download");
    std::fs::write(&path, bytes).expect("the download");
    Downloaded {
        path,
        blake3: digest(bytes).blake3_hex(),
        version: Version::new(1, 2, 0),
    }
}

#[test]
fn the_verified_setup_is_kept_under_its_download_name() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = RunSetup::new(
        PathBuf::from(r"C:\app"),
        InstalledFor::OneUser,
        updates.path().to_owned(),
    );
    setup.replace(&downloaded(updates.path(), b"setup")).expect("kept");
    let kept = updates.path().join("kartres-update-setup-1.2.0.exe");
    assert_eq!(std::fs::read(kept).expect("the kept setup"), b"setup");
}

#[test]
fn a_kept_setup_changed_since_is_never_started() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = RunSetup::new(
        PathBuf::from(r"C:\app"),
        InstalledFor::OneUser,
        updates.path().to_owned(),
    );
    setup.replace(&downloaded(updates.path(), b"setup")).expect("kept");
    std::fs::write(updates.path().join("kartres-update-setup-1.2.0.exe"), b"changed").expect("tampered");
    let error = setup.start(RunningCopy::WaitForItToQuit).expect_err("refused");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(
        !updates.path().join(PENDING_NOTE).exists(),
        "no note for a setup that never ran"
    );
}

#[test]
fn a_file_with_no_release_is_refused_and_nothing_is_kept() {
    struct Bare<'a>(&'a Downloaded);
    impl Staged for Bare<'_> {
        fn path(&self) -> &Path {
            self.0.path()
        }
        fn blake3(&self) -> &'static str {
            ""
        }
    }
    let updates = tempfile::tempdir().expect("a folder");
    let setup = RunSetup::new(
        PathBuf::from(r"C:\app"),
        InstalledFor::OneUser,
        updates.path().to_owned(),
    );
    let bare = Downloaded {
        path: updates.path().join("x"),
        blake3: String::new(),
        version: Version::new(0, 0, 0),
    };
    assert!(matches!(setup.replace(&Bare(&bare)), Err(InstallError::Replace(_))));
    assert!(setup.start(RunningCopy::WaitForItToQuit).is_err(), "nothing kept");
}

#[test]
fn a_setup_that_could_not_start_is_told_at_the_next_start() {
    let updates = tempfile::tempdir().expect("a folder");
    let setup = RunSetup::new(
        PathBuf::from(r"C:\app"),
        InstalledFor::OneUser,
        updates.path().to_owned(),
    );
    setup.replace(&downloaded(updates.path(), b"setup")).expect("kept");
    std::fs::remove_file(updates.path().join("kartres-update-setup-1.2.0.exe")).expect("quarantined");
    setup.restart(Path::new(""), &[]).expect_err("gone");
    let told = failed_setup(updates.path(), &Version::new(1, 1, 0)).expect("told");
    assert_eq!(told.version, Version::new(1, 2, 0));
    let log = std::fs::read_to_string(told.log).expect("its log");
    assert!(log.starts_with("The installer could not be started"), "{log}");
}

/// Between the check and the answer to Windows' prompt, nothing of the user's may put another file in its place.
#[cfg(windows)]
#[test]
fn a_held_setup_can_be_read_but_not_changed_moved_or_deleted() {
    let updates = tempfile::tempdir().expect("a folder");
    let path = updates.path().join("setup.exe");
    std::fs::write(&path, b"setup").expect("the setup");
    let held = hold(&path).expect("held");
    assert!(copy_has_hash(&path, &digest(b"setup").blake3_hex()).is_ok());
    assert!(std::fs::write(&path, b"other").is_err());
    assert!(std::fs::rename(&path, updates.path().join("moved.exe")).is_err());
    assert!(std::fs::remove_file(&path).is_err());
    drop(held);
    std::fs::remove_file(&path).expect("free again");
}
