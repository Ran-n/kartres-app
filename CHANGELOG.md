<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:37.985113
+ Revised: 	2026/12/24 09:53:58.928886
-->

# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- The DNA mascot, with the subscription: a strand that turns in space about its own axis. Each session joins its next pairs, a full cycle makes it spin, and each level leaves it better wound and with another end capped. It has its own sounds and reactions.
- The checks fail on a dependency with a known vulnerability (`cargo audit`).

### Changed

- The license is now PBL v2.1; earlier releases stay under v2.0.
- The subscription's mascots stand in threes in Settings, larger and sharper.
- The checks run on the PC before each push, and on GitHub only for pull requests and by hand.
- The window and the web view run on newer versions of their crates, through a patched copy of Dioxus's desktop part (`vendor/dioxus-desktop`): the app no longer depends on the six crates RustSec lists as unmaintained or unsound, and has 79 fewer in all.

### Removed

- Codeberg, from publishing a release.

### Fixed

- A setting this version did not know, such as a newer mascot chosen on another device, threw away every other setting: now only that one takes its default.
- Publishing stopped before it was done when GitLab refused to tell the size of each file: it is asked for all of them at once.

## [0.1.0] - 2026-12-23

### Added

- Training engine: estimated strength from load, reps and how a set felt; double progression; first loads found set by set; lighter sessions after time off; and a cycle whose length follows the results.
- Workout, one set at a time: today, the set, how it felt, rest and session end, on a push, pull and legs starter plan.
- Wheel and triskele mascots, which sound and vibrate after each set and play the session's result at its end.
- Sessions kept on the device and found again when the app is closed half way.
- Settings for language, theme, mascot and sound, and an About section.
- Galician, English, Spanish, Portuguese, French, German and Esperanto.
- Development guide sections on building for Android, driving the Windows and Android apps, and making a release.
- Android app drawn behind the status and navigation bars, whose icons follow the theme.
- Onboarding: goal, days a week, experience, equipment, what hurts and mascot, one question a screen, then the week in short.
- Plans made from the answers: whole body, upper and lower, or push, pull and legs, for a gym, dumbbells at home or the body alone. Exercises that strain a sore part are swapped or left out, and the week says which.
- Body-weight exercises, which progress in reps.
- Question before the first set of an exercise, for people who have trained before: the weight they usually lift, or finding it set by set.
- "Your plan" in Settings, to answer the questions again without losing the weights already won. A session left open goes on as it began.
- Accounts with a username, a password and a recovery code: making one, signing in, recovering, changing the password, seeing and signing out devices, downloading everything and deleting it.
- Training and settings kept in the account and brought to every device signed in. The app can be started and used without a connection, and sends what was trained later.
- History: every session with its sets, the strength of each exercise over time, the levels won and lost with the mascot's moment to see again, body weight and cardio. Entries can be removed.
- Pro mode: routines of the person's own with every number to set, their own exercises, a coach's plan pasted as text, a cycle of a chosen length, and the reps in reserve beside how a set felt.
- Subscription, paid on Stripe's page: eight more mascots, the mascot's colour, Roman numerals and three more ways to show the level.
- Privacy page, in English and Galician.
- Harder variations of the main lifts after each adaptation, named at the session's end.
- Levels lost when the lifts that earned them fall back, confirmed over two sessions.
- "Rough day" switch before a session: it can win a step but never lose one.
- Fourteen more exercises.
- `--server` and `--grant` for the web walk, to run it against a real `kartres-server`.
- Sessions left open for six hours end by themselves at their last set.
- Updater on Windows and Android: a daily check with GitHub and GitLab that can be turned off, and new versions fetched, checked against the release key and put in place from the app.
- Windows installer, which needs no administrator, and a portable program in one file.
- Android packages for each kind of processor, and one for all of them.
- Web release, which opens without a connection once visited and can be added to a phone's home screen.
- Android on 32-bit ARM phones, through a patched copy of Dioxus's asset crate.
- App icon: the wheel, part of the way through its cycle.
- Release workflow, which can be rehearsed without a tag, and scripts that build, sign and publish every file on the three forges.
- Tests of the installer, of an update in the real Windows and Android apps, of fast typing on Windows, of the crates that touch the system on Android itself, and of the web release without its host.

### Changed

- Sets and ends now name their session in the log, and records are replayed by their moment and id, so two devices with the same records always agree. Logs of earlier builds are not read.
- Sessions after a deload never count as a decline.
- Google's backup of the Android app is off: the account keeps the training.
- Web walk-through runs in Playwright's own Chromium instead of the installed Edge, whose start from a script crashed Windows 10.

### Fixed

- Privacy page saying the server's backups were encrypted and kept for 30 days: they are kept for 14 and only the service can read them.
- White flash while the Android and Windows apps started.
- First screen shown for a moment without its styles on a cold start.
- Wide white scrollbar on Windows: it is thin and takes the colours of the theme.
- Android app closing when a system setting changed while it was open, such as the phone going dark.
- Android's Back closing the app with a crash; it now goes back one screen, or leaves the app in the background.
- "As the system" theme staying light on a dark Android phone.
- Mascot glows drawn grey instead of red on Android 14's web view.
- Training never saved on Android, whose Rust has no file locks.
- Letters lost when typing fast on Windows and Android, unseen in a hidden password.
- Page called "Dioxus app" by screen readers on Windows and Android.
- Warnings in the Android log at every start about update leftovers it can't have.
