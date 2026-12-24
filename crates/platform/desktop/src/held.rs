/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 23:01:45.396690
+ Revised: 	2026/12/24 23:01:45.396690
*/

//! A file kept as it is while something is decided about it: nobody can write over it, rename it or delete it, nor
//! the folders it is in, and it is named by where it really is. A path through a link would not do: the link can be
//! pointed elsewhere after the file was checked. Only Windows holds files this way.

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

/// A file held until this is dropped.
#[derive(Debug)]
pub struct HeldFile {
    _file: File,
    path: PathBuf,
}

impl HeldFile {
    /// Holds the file at `path`.
    ///
    /// # Errors
    /// When it can't be opened, is open for writing somewhere, or its real place can't be told.
    pub fn hold(path: &Path) -> io::Result<Self> {
        let mut options = File::options();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            const FILE_SHARE_READ: u32 = 1;
            options.share_mode(FILE_SHARE_READ);
        }
        let file = options.open(path)?;
        #[cfg(windows)]
        let path = windows::real_path(&file)?;
        #[cfg(not(windows))]
        let path = path.to_owned();
        Ok(Self { _file: file, path })
    }

    /// Where the file really is, with every link followed.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(windows)]
mod windows {
    use std::ffi::OsString;
    use std::fs::File;
    use std::io;
    use std::os::windows::ffi::OsStringExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::PathBuf;

    use windows_sys::Win32::Storage::FileSystem::GetFinalPathNameByHandleW;

    /// The longest path Windows has, in UTF-16 units.
    const LONGEST: u32 = 32_768;

    /// The open file's own path, in the plain form that every program takes.
    pub fn real_path(file: &File) -> io::Result<PathBuf> {
        let mut buffer = vec![0_u16; LONGEST as usize];
        // SAFETY: the handle is open for as long as `file` lives, and the buffer has the length given.
        #[expect(unsafe_code, reason = "the standard library follows a path's links, not a handle's")]
        let length = unsafe { GetFinalPathNameByHandleW(file.as_raw_handle(), buffer.as_mut_ptr(), LONGEST, 0) };
        if length == 0 {
            return Err(io::Error::last_os_error());
        }
        let name = buffer
            .get(..length as usize)
            .ok_or_else(|| io::Error::other("the file's path is too long"))?;
        Ok(plain(OsString::from_wide(name)))
    }

    /// `\\?\C:\x` as `C:\x`, and `\\?\UNC\server\x` as `\\server\x`.
    fn plain(name: OsString) -> PathBuf {
        let Some(text) = name.to_str() else { return name.into() };
        if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{share}"));
        }
        PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(text))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_path_loses_its_long_form() {
            assert_eq!(plain(r"\\?\C:\a b\x.exe".into()), PathBuf::from(r"C:\a b\x.exe"));
            assert_eq!(plain(r"\\?\UNC\pc\x.exe".into()), PathBuf::from(r"\\pc\x.exe"));
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_held_file_can_be_read_but_not_changed_moved_or_deleted() {
        let folder = tempfile::tempdir().expect("a folder");
        let inside = folder.path().join("inside");
        std::fs::create_dir(&inside).expect("a folder in it");
        let path = inside.join("setup.exe");
        std::fs::write(&path, b"setup").expect("the file");
        let held = HeldFile::hold(&path).expect("held");
        assert_eq!(std::fs::read(held.path()).expect("read"), b"setup");
        assert!(std::fs::write(&path, b"other").is_err());
        assert!(std::fs::rename(&path, inside.join("moved.exe")).is_err());
        assert!(std::fs::remove_file(&path).is_err());
        assert!(
            std::fs::rename(&inside, folder.path().join("elsewhere")).is_err(),
            "its folder moved"
        );
        drop(held);
        std::fs::remove_file(&path).expect("free again");
    }

    /// A junction, which needs no rights: the way any program of the person's could lead an administrator elsewhere.
    #[test]
    fn a_link_pointed_elsewhere_after_the_hold_changes_nothing() {
        let folder = tempfile::tempdir().expect("a folder");
        let [good, bad, link] = ["good", "bad", "link"].map(|name| folder.path().join(name));
        for (place, text) in [(&good, "good"), (&bad, "bad")] {
            std::fs::create_dir(place).expect("a folder");
            std::fs::write(place.join("setup.exe"), text).expect("a file");
        }
        let point_to = |place: &Path| {
            let made = std::process::Command::new("cmd")
                .args(["/c", "mklink", "/J"])
                .args([&link, place])
                .output()
                .expect("cmd runs");
            assert!(made.status.success(), "{made:?}");
        };
        point_to(&good);
        let held = HeldFile::hold(&link.join("setup.exe")).expect("held");
        std::fs::remove_dir(&link).expect("the link goes");
        point_to(&bad);
        assert_eq!(std::fs::read_to_string(link.join("setup.exe")).expect("read"), "bad");
        assert_eq!(std::fs::read_to_string(held.path()).expect("read"), "good");
    }
}
