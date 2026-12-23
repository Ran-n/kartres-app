/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:28.752199
+ Revised: 	2026/12/23 18:22:28.752199
*/

//! Android: the verified APK goes to the system's package installer (`MainActivity.installApk`), Android's way for an
//! app to update itself. Android asks the person, refuses an APK signed with another key or of an older version, and
//! starts the new version itself.

use std::path::PathBuf;

use jni::objects::{JString, JValue};
use kartres_android::{JniError, with_activity};

use crate::{InstallError, Replacer, Staged};

/// The app's cache folder.
pub(super) fn cache_dir() -> Result<PathBuf, String> {
    with_activity(|env, activity| {
        let dir = env.call_method(activity, "getCacheDir", "()Ljava/io/File;", &[])?.l()?;
        let path = env
            .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])?
            .l()?;
        let path: String = env.get_string(&JString::from(path))?.into();
        Ok::<_, JniError>(PathBuf::from(path))
    })
    .map_err(|e| e.to_string())
}

/// Hands the download to Android's installer, which copies it before this returns.
pub(super) struct HandOver;

impl Replacer for HandOver {
    fn replace(&self, file: &dyn Staged) -> Result<(), InstallError> {
        let refusal = with_activity(|env, activity| {
            let path = env.new_string(file.path().display().to_string())?;
            let (name, takes) = ("installApk", "(Ljava/lang/String;)Ljava/lang/String;");
            let answer = env.call_method(activity, name, takes, &[JValue::Object(&path)])?.l()?;
            if answer.is_null() {
                return Ok(None);
            }
            let refusal: String = env.get_string(&JString::from(answer))?.into();
            Ok::<_, JniError>(Some(refusal))
        })
        .map_err(|e| InstallError::Replace(e.to_string()))?;
        refusal.map_or(Ok(()), |why| Err(InstallError::Replace(why)))
    }
}
