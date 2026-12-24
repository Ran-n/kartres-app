/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:12:02.391718
+ Revised: 	2026/12/24 23:01:49.428425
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

/// The person's download folder can be made a link to anywhere: an administrator's setup may not write there.
#[test]
fn a_setup_for_all_users_logs_beside_the_program() {
    let (folder, updates) = (Path::new("app"), Path::new("downloads"));
    let log = |whose| {
        let setup = RunSetup::new(folder.to_owned(), whose, updates.to_owned());
        setup.log(&Version::new(1, 2, 0))
    };
    assert_eq!(log(InstalledFor::AllUsers), folder.join("kartres-setup.log"));
    assert_eq!(
        log(InstalledFor::OneUser),
        updates.join("kartres-update-setup-1.2.0.log")
    );
}
