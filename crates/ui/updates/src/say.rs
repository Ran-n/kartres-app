/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:22:47.626269
+ Revised: 	2026/12/24 12:39:44.833276
*/

//! What the updater says, in the app's language.

use kartres_clock::time_of;
use kartres_i18n::{UpdateWords, fill};
use kartres_network::HttpError;
use kartres_updater::{DownloadError, Progress, ReleaseError, Status, UpdateError};
use semver::Version;

/// The last answer, as Settings says it; `checked_at` is when the forges last answered, and `waiting` a newer version
/// an earlier run found.
pub(crate) fn status(
    words: &UpdateWords,
    found: Option<&Status>,
    checked_at: Option<i64>,
    waiting: Option<&Version>,
) -> String {
    let time = checked_at.map(time_of).unwrap_or_default();
    match found {
        None if let Some(version) = waiting => fill(words.available, &[&version.to_string()]),
        None if checked_at.is_none() => words.never.to_owned(),
        None | Some(Status::UpToDate) => fill(words.latest, &[&time]),
        Some(Status::SourceBuild) => words.source.to_owned(),
        Some(Status::Available(offer)) => fill(words.available, &[&offer.release.version.to_string()]),
        Some(Status::NoBuild(version)) => fill(words.no_build, &[&version.to_string()]),
        Some(Status::Skipped(version)) => fill(words.skipped, &[&version.to_string()]),
        Some(Status::Failed(reasons)) => fill(words.failed, &[&each(words, reasons)]),
    }
}

/// Every forge with its own reason.
fn each(words: &UpdateWords, reasons: &[(String, ReleaseError)]) -> String {
    if reasons.is_empty() {
        return words.reasons[3].to_owned();
    }
    let said = reasons.iter().map(|(forge, err)| {
        let why = match err {
            ReleaseError::Http(err) => network(words, err),
            _ => words.reasons[3].to_owned(),
        };
        format!("{forge}: {why}")
    });
    said.collect::<Vec<_>>().join("; ")
}

fn network(words: &UpdateWords, err: &HttpError) -> String {
    let [slow, unknown, broken, senseless, open, status, _] = words.reasons;
    match err {
        HttpError::Timeout => slow.to_owned(),
        HttpError::HostNotFound => unknown.to_owned(),
        HttpError::ConnectionFailed => broken.to_owned(),
        HttpError::TooLarge => senseless.to_owned(),
        HttpError::NotHttps | HttpError::Tls => open.to_owned(),
        HttpError::Status(code) => fill(status, &[&code.to_string()]),
    }
}

/// Why `version` couldn't be made the running one.
pub(crate) fn failure(words: &UpdateWords, version: &Version, err: &UpdateError) -> String {
    let version = version.to_string();
    let why = match err {
        UpdateError::Install(err) => return fill(words.no_place, &[&version, &err.to_string()]),
        UpdateError::Download(err) => err,
    };
    let [slow, _, broken, senseless, _, _, disk] = words.reasons;
    let reason = match why {
        DownloadError::ChecksumMismatch => return fill(words.bad_sum, &[&version]),
        DownloadError::Signature(_) => return fill(words.bad_sign, &[&version]),
        DownloadError::Http(err) => &network(words, err),
        DownloadError::Stalled | DownloadError::TookTooLong => slow,
        DownloadError::Disk(_) => disk,
        DownloadError::BadChecksumFile | DownloadError::TooLarge => senseless,
        DownloadError::Truncated | DownloadError::Cancelled | DownloadError::Interrupted => broken,
    };
    fill(words.no_download, &[&version, reason])
}

/// How far the download of `version` is.
pub(crate) fn progress(words: &UpdateWords, version: &Version, step: Option<Progress>) -> String {
    let version = version.to_string();
    match step {
        Some(Progress::Percent(100)) => fill(words.installing, &[&version]),
        Some(Progress::Percent(done)) => fill(words.downloading, &[&version, &format!("{done} %")]),
        Some(Progress::Bytes(done)) => fill(words.downloading, &[&version, &format!("{} MiB", done >> 20)]),
        None => fill(words.downloading, &[&version, ""]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kartres_i18n::Lang;
    use kartres_updater::InstallError;

    #[test]
    fn a_failed_check_names_each_forge_and_its_reason() {
        let words = &Lang::En.strings().updates;
        let failed = Status::Failed(vec![
            ("GitHub".into(), HttpError::Status(429).into()),
            ("GitLab".into(), ReleaseError::Unparsable),
        ]);
        assert_eq!(
            status(words, Some(&failed), None, None),
            "Couldn’t check for updates: GitHub: the server answered 429; GitLab: the answer made no sense."
        );
    }

    #[test]
    fn a_version_found_before_the_restart_is_no_up_to_date() {
        let words = &Lang::En.strings().updates;
        let newer = Version::new(1, 2, 3);
        assert_eq!(
            status(words, None, Some(0), Some(&newer)),
            "Kartres 1.2.3 is available."
        );
        assert!(status(words, None, Some(0), None).starts_with("Kartres is up to date"));
    }

    #[test]
    fn a_refused_download_says_so_in_every_language() {
        let version = Version::new(1, 2, 3);
        for lang in Lang::ALL {
            let words = &lang.strings().updates;
            let sum = failure(words, &version, &DownloadError::ChecksumMismatch.into());
            let place = failure(words, &version, &InstallError::Replace("no room".into()).into());
            assert!(sum.contains("1.2.3") && !sum.contains("{}"), "{sum}");
            assert!(place.contains("1.2.3") && place.contains("no room"), "{place}");
        }
    }
}
