/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.041526
+ Revised: 	2026/12/24 18:58:19.026085
*/

//! The installer's entry under `…\Uninstall`: in `HKEY_LOCAL_MACHINE` when it installed for all users, in
//! `HKEY_CURRENT_USER` when for one. Other systems have no such record.

use std::path::PathBuf;

/// Whom a copy was installed for, which is also where its record is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstalledFor {
    /// Everybody on this computer: only an administrator may change the copy or its record.
    AllUsers,
    /// This user alone.
    OneUser,
}

/// One uninstall entry, by its key path under the hive.
pub struct UninstallEntry {
    #[cfg_attr(not(windows), expect(dead_code, reason = "only Windows has an installed-app record"))]
    whose: InstalledFor,
    #[cfg_attr(not(windows), expect(dead_code, reason = "only Windows has an installed-app record"))]
    key: String,
}

/// What an update writes into the record.
#[derive(Debug, Clone, Copy)]
pub struct RecordFields<'a> {
    /// The name the app is listed under.
    pub display_name: &'a str,
    /// The full version text shown beside the name.
    pub version: &'a str,
    /// The major version number.
    pub major: u32,
    /// The minor version number.
    pub minor: u32,
}

impl UninstallEntry {
    /// The entry at `key`, a path under the hive `whose` names (for example
    /// `Software\Microsoft\Windows\CurrentVersion\Uninstall\<app>`). Creating it is not done here:
    /// the installer writes it, and [`UninstallEntry::write`] only updates an existing one.
    #[must_use]
    pub fn new(whose: InstalledFor, key: &str) -> Self {
        Self {
            whose,
            key: key.to_owned(),
        }
    }
}

#[cfg(windows)]
mod windows {
    use std::io;

    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};

    use super::{InstalledFor, PathBuf, RecordFields, UninstallEntry};

    impl UninstallEntry {
        fn open(&self, access: u32) -> io::Result<Option<RegKey>> {
            let hive = match self.whose {
                InstalledFor::AllUsers => HKEY_LOCAL_MACHINE,
                InstalledFor::OneUser => HKEY_CURRENT_USER,
            };
            match RegKey::predef(hive).open_subkey_with_flags(&self.key, access) {
                Ok(key) => Ok(Some(key)),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(error),
            }
        }

        fn text(&self, name: &str) -> io::Result<Option<String>> {
            let Some(key) = self.open(KEY_READ)? else {
                return Ok(None);
            };
            match key.get_value::<String, _>(name) {
                Ok(value) => Ok(Some(value)),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(error),
            }
        }

        /// The folder Inno Setup installed into (`InstallLocation`), when installed.
        ///
        /// # Errors
        /// When the entry exists but the registry cannot be read; a missing entry is `None`, not an error.
        pub fn install_location(&self) -> io::Result<Option<PathBuf>> {
            Ok(self
                .text("InstallLocation")?
                .filter(|text| !text.is_empty())
                .map(PathBuf::from))
        }

        /// The version text the record shows, when installed.
        ///
        /// # Errors
        /// When the entry exists but the registry cannot be read; a missing entry is `None`, not an error.
        pub fn display_version(&self) -> io::Result<Option<String>> {
            self.text("DisplayVersion")
        }

        /// Writes the name and version numbers, then `DisplayVersion` last, so a partial
        /// failure leaves the version stale and the next start tries again.
        ///
        /// # Errors
        /// When the entry does not exist, or a value cannot be written to the registry.
        pub fn write(&self, fields: &RecordFields<'_>) -> io::Result<()> {
            let key = self
                .open(KEY_READ | KEY_WRITE)?
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
            key.set_value("DisplayName", &fields.display_name)?;
            for name in ["VersionMajor", "MajorVersion"] {
                key.set_value(name, &fields.major)?;
            }
            for name in ["VersionMinor", "MinorVersion"] {
                key.set_value(name, &fields.minor)?;
            }
            key.set_value("DisplayVersion", &fields.version)
        }
    }
}

#[cfg(not(windows))]
impl UninstallEntry {
    /// Always `None` here: only Windows has an installed-app record.
    ///
    /// # Errors
    /// Never on this system.
    pub fn install_location(&self) -> std::io::Result<Option<PathBuf>> {
        Ok(None)
    }

    /// Always `None` here: only Windows has an installed-app record.
    ///
    /// # Errors
    /// Never on this system.
    pub fn display_version(&self) -> std::io::Result<Option<String>> {
        Ok(None)
    }

    /// Always fails here: only Windows has an installed-app record to write.
    ///
    /// # Errors
    /// Always, with `Unsupported`, on this system.
    pub fn write(&self, _fields: &RecordFields<'_>) -> std::io::Result<()> {
        Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn a_missing_entry_reads_as_not_installed() {
        for whose in [InstalledFor::AllUsers, InstalledFor::OneUser] {
            let entry = UninstallEntry::new(whose, r"Software\kartres-tests\no-such-entry");
            assert_eq!(entry.install_location().unwrap(), None);
            assert_eq!(entry.display_version().unwrap(), None);
        }
    }
}
