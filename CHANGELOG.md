<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:37.985113
+ Revised: 	2026/12/27 11:53:35.277494
-->

# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.0] - 2026-12-27

### Changed

- The language is changed from a flag that opens a list, each language with its flag and its own name. It is in the top right corner of every screen before the plan, signing in included, and in Settings.
- The Android and Windows apps look for a new version two seconds after every start, whenever the last check was, then every hour while open, and 15 minutes after a check that failed. They did it once a day, so a release could go unannounced until the next one.
- Before Settings can be reached, a new version is announced even with the checks switched off or that version passed over.
- An app that meets records of a newer version looks for it even with the checks switched off, and tries again after 1, 2, 4… minutes when a check fails. The version offered then can't be passed over.
- The privacy notes say when the apps ask GitHub and GitLab now, and when that can't be switched off.

### Fixed

- **Update** did nothing when it was pressed while a check was under way.
- The link to the maker in About had the browser's blue instead of the app's own colours.

## [0.3.0] - 2026-12-24

### Changed

- The Windows installer proposes everybody on the computer, in Program Files, and still offers one user alone. Copies already installed stay as they are and update without an administrator.
- An update of a copy installed for everybody asks for an administrator, and after a no the version there was opens again. That installer writes nothing in the person's own folders, where another program could lead it elsewhere.
- The app has a new icon: a barbell woven as one Celtic ribbon, rising from light to heavy.
- A release is drafted only after the installer for everybody, the start as an administrator it needs, and the app opening again and staying open after such an update have been tried on Windows.

### Fixed

- When a slow answer from the server made the browser hold back the payment page, nothing opened and the screen said to finish there. A button under that text opens it.

## [0.2.0] - 2026-12-24

### Added

- The DNA mascot, with the subscription: a strand that turns in space about its own axis. Each session joins its next pairs, a full cycle makes it spin, and each level leaves it better wound and with another end capped. It has its own sounds and reactions.
- About links to the source code, the releases, what changed and where to report a problem, says which build it is, and saves the licences of everything inside the app.
- A user guide, and a README with pictures, questions and first steps.
- Screen readers are told the heading of each new screen and of each step of a session, the questions, the history and Pro mode, and the strength and weight charts can be read as lists.
- A Windows computer without Microsoft Edge WebView2 is told so and sent to Microsoft's page: the app closed without a word.
- The installer asks before it puts an older version over a newer one.
- The checks fail on a dependency with a known vulnerability (`cargo audit`).

### Changed

- The license is now PBL v2.1; earlier releases stay under v2.0.
- After a long break the first session of every exercise is lighter and sets a new starting point. Only the first day was lighter, and it always looked like a step back.
- When a plan changes an exercise's rep range, its weight follows from the strength shown, and the old range's weight comes back with it.
- "Your plan" asks before it replaces a routine of the person's own, and no longer asks for the mascot again.
- Pro mode warns before unsaved changes are left, and removes a day only after a second tap.
- A second tap within a third of a second in the same place no longer answers the screen that has just appeared.
- The privacy page says what the server counts and logs, what Cloudflare and GitHub can see, when the app asks the servers something, and that settings stay on the device. About links to it.
- A coach's plan names what was left out: an exercise written twice in a day, and days past the 14th.
- "Up to date" gives the date of the last check when it wasn't today.
- The subscription's mascots stand in threes in Settings, larger and sharper.
- The checks run on the PC before each push, and on GitHub only for pull requests and by hand.
- The window and the web view run on newer versions of their crates, through a patched copy of Dioxus's desktop part (`vendor/dioxus-desktop`): the app no longer depends on the six crates RustSec lists as unmaintained or unsound, and has 79 fewer in all.

### Removed

- Codeberg, from publishing a release.

### Fixed

- Signing in while the connection dropped went on to the questions, and answering them replaced the account's plan on every device.
- Leaving the sign-in or sign-out screen half way stopped syncing until the app was closed.
- Two windows open at once could mix two accounts, or lose the older history when one of them signed out.
- A session forgotten the day before was offered again when the app had stayed open in the background.
- In a routine with one exercise in two rep ranges, the wrong range could decide when the cycle was full.
- Settings changed while the session had expired never reached the account.
- The mascot that wakes with a new plan showed an old level, and stayed still when a subscription had ended.
- "Not saved yet" blamed the connection when it was the server that had refused.
- A session ended on one device stopped counting the sets another device added to it.
- A session in which no rep was managed did not lighten the next one.
- The sessions of a day the new plan no longer has were lost from the count.
- A pasted coach's plan with some rare characters closed the app.
- What could not be written to a full device was lost: it is kept in memory, tried again every second, and signing out waits for it.
- Another tab that signed in to another account went on writing to the first.
- Syncing could start in the middle of a session.
- Deleting or leaving an account that failed half way could forget the account and keep its training: the account now goes last.
- Losing a level played no animation of its own.
- Reduced motion left out the word "Adapted".
- The mascot's sound engine ran on after its sounds had ended, and used battery.
- A long account download on a slow connection was given up after 20 seconds.
- An expired session, a slow answer or a refusal in the subscription and account screens left them without a word or a way to try again.
- The same body weight touched twice was logged twice.
- An update chosen just before the app closed was forgotten, and a version without a build for this system was not looked for again until the next day.
- After a failed check the app waited a day: it asks again every hour.
- An installer that failed to start left the app closed and said nothing: the app opens again and names the log.
- A download that failed on one forge was not tried on the other.
- An Android update refused or given up in the system's dialog stayed at "installing".
- Texts with a number used the plural for one, and several translations were corrected in Galician, Portuguese, French and Esperanto.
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
