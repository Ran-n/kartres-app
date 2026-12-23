/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 09:24:06.644140
+ Revised: 	2026/12/23 18:22:26.438903
*/

//! Putting a verified file in place of the program. The copy beside the program is checked against the verified hash
//! before it is moved into place.

use std::io;
use std::path::Path;

use kartres_desktop::replace_program;

use crate::install::{InstallError, Staged};
use crate::signature::hashes::{Digests, digest_file};

/// The copy beside the program must hash to the verified download's BLAKE3.
///
/// # Errors
/// When the copy cannot be read, or its hash is not the verified one (`InvalidData`).
pub fn copy_has_hash(copy: &Path, blake3: &str) -> io::Result<()> {
    has_blake3(&digest_file(copy)?, blake3)
}

/// Whether `digests` carry the BLAKE3 `blake3` (hex, either case); a mismatch is `InvalidData`,
/// which the swap reads as a checksum refusal.
pub fn has_blake3(digests: &Digests, blake3: &str) -> io::Result<()> {
    if digests.blake3_hex().eq_ignore_ascii_case(blake3) {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the copy doesn't match the signed checksum",
        ))
    }
}

/// Replaces `program` with the verified file; `schedule` has the old program removed after this process exits.
///
/// # Errors
/// [`InstallError::Replace`] when the folder can't be written or the copy isn't the verified file; the program is then
/// as it was.
pub fn replace_program_file(
    program: &Path,
    file: &dyn Staged,
    schedule: &dyn Fn(&Path) -> io::Result<()>,
) -> Result<(), InstallError> {
    let aside = replace_program(program, file.path(), &|copy: &Path| copy_has_hash(copy, file.blake3()))
        .map_err(|error| InstallError::Replace(error.to_string()))?;
    if let Err(error) = schedule(&aside) {
        tracing::warn!(target: "kartres::update", %error, "the old program couldn't be scheduled for deletion; it is removed at the next start");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::PathBuf;

    use super::*;
    use crate::signature::hashes::digest;

    struct Verified {
        path: PathBuf,
        blake3: String,
    }

    impl Staged for Verified {
        fn path(&self) -> &Path {
            &self.path
        }

        fn blake3(&self) -> &str {
            &self.blake3
        }
    }

    /// A scratch program and a download with `bytes`; the download's hash is `signed`.
    fn scene(bytes: &[u8], signed: &[u8]) -> (tempfile::TempDir, PathBuf, Verified) {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("kartres.exe");
        let download = folder.path().join("kartres-update-3");
        std::fs::write(&program, b"old version").unwrap();
        std::fs::write(&download, bytes).unwrap();
        let verified = Verified {
            path: download,
            blake3: digest(signed).blake3_hex(),
        };
        (folder, program, verified)
    }

    #[test]
    fn a_writable_program_gets_the_verified_copy_and_its_old_copy_is_scheduled() {
        let (_folder, program, verified) = scene(b"new version", b"new version");
        let scheduled = RefCell::new(Vec::new());
        let schedule = |path: &Path| -> io::Result<()> {
            scheduled.borrow_mut().push(path.to_path_buf());
            Ok(())
        };
        replace_program_file(&program, &verified, &schedule).unwrap();
        assert_eq!(std::fs::read(&program).unwrap(), b"new version");
        assert_eq!(scheduled.borrow().len(), 1);
        assert!(scheduled.borrow()[0].ends_with("kartres.exe.old"));
    }

    #[test]
    fn a_copy_that_is_not_the_verified_file_is_refused_and_nothing_moves() {
        let (folder, program, verified) = scene(b"tampered", b"new version");
        let schedule = |_: &Path| -> io::Result<()> { Ok(()) };
        let error = replace_program_file(&program, &verified, &schedule).unwrap_err();
        assert!(matches!(error, InstallError::Replace(_)), "{error:?}");
        assert_eq!(std::fs::read(&program).unwrap(), b"old version");
        assert!(!folder.path().join("kartres.exe.old").exists());
    }

    #[test]
    fn a_failed_schedule_still_counts_as_replaced() {
        let (_folder, program, verified) = scene(b"new version", b"new version");
        let fail = |_: &Path| -> io::Result<()> { Err(io::Error::other("no scheduler")) };
        replace_program_file(&program, &verified, &fail).unwrap();
        assert_eq!(std::fs::read(&program).unwrap(), b"new version");
    }

    #[test]
    fn copy_has_hash_accepts_only_the_matching_bytes() {
        let folder = tempfile::tempdir().unwrap();
        let copy = folder.path().join("copy");
        std::fs::write(&copy, b"abc").unwrap();
        let hash = digest(b"abc").blake3_hex();
        assert!(copy_has_hash(&copy, &hash.to_uppercase()).is_ok());
        assert_eq!(
            copy_has_hash(&copy, &digest(b"x").blake3_hex()).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}
