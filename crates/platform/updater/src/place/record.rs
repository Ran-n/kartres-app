/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:19.986488
+ Revised: 	2026/12/24 18:58:19.249041
*/

//! The installed-app record in the registry, as the updater reads and writes it.

use std::path::PathBuf;

use crate::{InstallRecord, RecordValues, UNINSTALL_KEY};
use kartres_desktop::{InstalledFor, RecordFields, UninstallEntry};

/// The installer's uninstall entry.
pub struct WindowsRecord(UninstallEntry);

impl WindowsRecord {
    /// The entry of a copy installed for `whose`, or in a debug build the one `KARTRES_UPDATE_RECORD` names.
    pub fn of(whose: InstalledFor) -> Self {
        let key = crate::overrides::value(crate::overrides::RECORD_VAR);
        Self(UninstallEntry::new(whose, key.as_deref().unwrap_or(UNINSTALL_KEY)))
    }
}

impl InstallRecord for WindowsRecord {
    fn installed_folder(&self) -> Result<Option<PathBuf>, String> {
        self.0.install_location().map_err(|error| error.to_string())
    }

    fn version(&self) -> Result<Option<String>, String> {
        self.0.display_version().map_err(|error| error.to_string())
    }

    fn write(&self, values: &RecordValues) -> Result<(), String> {
        let fields = RecordFields {
            display_name: &values.display_name,
            version: &values.display_version,
            major: values.major,
            minor: values.minor,
        };
        self.0.write(&fields).map_err(|error| error.to_string())
    }
}
