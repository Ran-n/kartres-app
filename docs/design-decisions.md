<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.520597
+ Revised: 	2026/12/27 11:41:55.792366
-->

# Design decisions

[README](../README.md) · [User guide](user-guide.md) · [Development guide](development.md) · **Design decisions**

## Stack and source tree

Rust and Dioxus 0.7 for Android, the web and the desktop, in one Cargo workspace. Dioxus draws in a web view on every
target, which lets the mascots' SVG, CSS and Web Audio run as they were designed.

- `crates/app/kartres` starts the app on each platform.
- `crates/model/` holds the rules: `training` (the engine), `workout` (the log and its state), `i18n` (the texts).
  No Dioxus, no clock, no storage.
- `crates/ui/` holds the screens. They read the state from `App` and change it only through it.
- `crates/platform/` holds what differs per target: the clock, the data folder, the store, the network and the account
  server's client, the updater, the window and the Android bridge.
- `crates/tools/sign` makes and signs the releases' keys and files. It is never part of the app.
- `vendor/` holds two patched Dioxus crates; each one's `PATCHED.md` says why.

`app` may use everything; `ui` uses `model` and `platform`; `model` uses only `model`. `platform/storage` and `platform/remote`
also use `model/workout`, because they keep and send that crate's records.

Two things are longer than the house rules like. `mascot.js` is one file because it is one drawing: the mascots share its
helpers, and it is fetched whole into the frame. A component's `rsx!` may pass 40 lines, because splitting a screen's
markup in the middle hides its shape.

## The engine is integer arithmetic

Every device works the state out from the log by itself, so a browser, a phone and a computer must agree to the last
digit. The server only keeps the records and never reads them. Loads are grams, reserves are tenths of a rep, changes are basis points. There is no floating point.

## An append-only log

Each started session, finished set and ended session is one record with an id made on the device. Loads, marks, the
cycle and an open session are rebuilt from the records. So a session survives the app being closed, a record received
twice changes nothing, and syncing means exchanging records. Files hold one JSON record a line; the browser holds one
`localStorage` key a record. Browsers give a site about 5 MB there, which should hold years of training.

`Journal` replays the records by their moment and then their id, whatever order they arrive in, so two devices with the
same records always show the same training. A set and an end name their session, whose id is its first record's: two
devices training at once don't mix. A record of a kind this version doesn't know is kept as it came and skipped.
`tests/it/journal.rs` holds the exact lines; a change that breaks one breaks people's history.

## The outbox

A record made on the device goes to `outbox.jsonl` (`kartres-outbox-` keys in a browser) in one write, and moves to the
journal once the server has it. Stopping at any point leaves a record in both places at worst, which counts once. A
round of syncing sends the outbox, then asks for what came after the last cursor. It runs when a session begins or ends
and five minutes after the last round, never in the middle of a session. A record that couldn't be written to the device
is kept in memory and tried again every second, and the app says so.

A device holds one account's training. When the server ends its session, only the same account can sign in again;
signing out clears the device, after asking when something hasn't reached the account.

Whoever writes records holds a lock inside the app and one on a file, which keeps a second copy out. Android has only the
first: Rust gives it no file locks, and it never runs an app twice.

## Two copies on one device

Two tabs, or two windows, share what the device holds. When one signs in, out or to another account, the other notices
(at once in a browser, within five seconds elsewhere, and before it writes anything) and reads everything again.

## A plan is only asked for once the account has answered

Signing in shows the questions only after everything the account holds has come down once. An answer given before that
would log a new plan, and it would replace the real one on every device.

## Results are compared with a mark

An exercise is measured against the last figure it was credited for, not the session before. Gains of 1–2% a session
would otherwise stay inside the 5% noise for ever.

A target belongs to its rep range. When a plan changes an exercise's range, the load for the new range is worked out from
the strength shown in the old one, and the old range's target is kept for the day it comes back.

After a break long enough to lighten the load, the first session of each exercise is lighter and sets its mark again.
Measured against the old one, everyone who came back would seem to have declined.

A session ended on one device while another was still training it goes on: an end that has sets after it doesn't count.

## The mascot runs in a frame

`crates/ui/mascot/assets/mascot.js` is the design demo's own code with a small message bridge at the end. The frame
keeps its styles apart from the app's. It stays mounted during a workout, out of sight, because the sounds after each
set are the mascot's own. At the session's end the frame becomes the whole screen: the result's word and the line under
it are drawn inside it, as part of the animation, and a tap anywhere leaves.

The file was carried over from the demo once and then changed (settings come from `window.KARTRES` instead of
`localStorage`, only the chosen mascot is built, the page's own controls are gone). It is not generated, so a change to
a mascot in the demo has to be made here too. Settings
shows the subscription's mascots as pictures that `packaging/mascot_pictures.py` draws from the same code.

## One timer

The page's timer ticks the app's time once a second (`use_ticker` in `crates/ui/workspace`). Every target has a page;
they do not share any other timer.

## The page holds what is typed

On Windows and Android the app and its page are two programs: a letter reaches the app a moment after it is typed, and a
`value` drawn from the app's copy comes back later still, undoing the letters typed meanwhile. So no `input` has a `value`.
`TextLine` gives its first text once and then only listens. When the app has to change the text, `Typed::replace` draws a
new field in the old one's place, because the page ignores a first value once something was typed.

## Fonts

Grenze and Spectral are bundled, because the app works offline. Both were checked to have every letter the seven
languages need, Esperanto's included; check the same before changing a font or adding a language.

## Android has its own activity and manifest

`Dioxus.toml` names `packaging/android/MainActivity.kt` and `AndroidManifest.xml` in place of the ones `dx` writes:

- The app draws behind the system bars. The web view's `env(safe-area-inset-*)` counts only the camera's cutout, so the
  activity gives the page the bars' real sizes (`crates/ui/shared/src/bars.rs`).
- The manifest lists every configuration change. The Rust side can't survive the activity being made again, so a change
  left out closes the app.
- Back presses the element the page marks `data-back`; a screen without one goes to the background. Ending the activity
  crashes the app, for the same reason.
- The theme is DayNight, because the web view reports a dark system only to an app whose own theme is dark.

## No color-mix inside drop-shadow

Chrome 113, the web view of Android 14's system image, draws `color-mix` inside `drop-shadow` in the text's colour.
Glows use a colour of their own instead: `--glow` in the app, `--red-rgb` in the mascot.

## The log keeps the whole plan

Onboarding's answers and the plan made from them are one record. The plan could be made again from the answers, but a
later version may make a different one, and old sessions must still read as they were. A log without that record is
read with the push, pull and legs plan the first version had. Taking up a new plan keeps the load and the mark of
every exercise already trained.

## Rules Pro mode can change

A `Scheme` carries its own step, tops and fails (`rules.rs`), and a `Plan` its own cycle length. They are written to the
log only when changed.

## Pro plans belong to the person

A plan the person wrote carries `own`, and its days are `Day::Own` with a name of their own: the engine trains it, but
never swaps its exercises after an adaptation. When a subscription ends the routine stays and only writing it closes. The
mascot goes back to a free look, and the choice waits in the settings.

## Reading a coach's text

`import.rs` reads one exercise a line, its name followed by `sets x reps`, or a table's columns; any other line is a day.
Names are matched in all seven languages, without accents. An exercise nobody knows is made, loaded as on a machine. The
draft is always shown before it is saved, so a wrong reading costs nothing.

## Losing a level

Each level remembers the marks of the main lifts that earned it. It is lost when, with no step left to lose, a main lift
declines (two sessions in a row) and stands under that mark. A rough day, or a load the engine itself brought down, can
never count as a decline. A main lift the adaptation itself brought in has no mark from that level, so there a confirmed
decline is enough.

## How a plan is made

`make.rs` in `crates/model/workout` goes from the days to a split, from each day to movements, and from each movement
to a list of exercises for the equipment. The first exercise that strains no sore part is taken; with none, the
movement is left out. Which exercise strains what (`Exercise::strains`) is a product choice: no source was found.

## The body alone

With no load to add, reps carry the progress. Every three reps won count as once at the top of a range, the pace of a
load climbing through eight, nine and ten; waiting for the top of a wide range made some cycles take twice as long.
For the estimate of strength the body counts as a fixed 60 kg: results are only compared with the same exercise, so
the figure changes nothing.

## The updater

- **It asks GitHub and GitLab together**, so one of them being down or blocked doesn't leave anybody on an old version.
- **Every start checks**, two seconds in, however recent the last check was, so a new version is said as soon as the app
  opens. While it stays open it asks again an hour after an answer, and 15 minutes after a failure or a release still
  going up. An app that was asleep asks when it is back, if that time has passed.
- **Before Settings can be reached** (signing in, the recovery code, the first questions) the check runs even when it was
  switched off, and a version passed over is offered again: that message is the only way to update from there.
- **A file is put in place only if** its signature, by a key built into the app, covers its version, its name and its
  checksum. A forge taken over can hold an update back, but can't make one.
- **A copy put in place by the installer runs the next installer; a portable one swaps its own file.** Android's own
  installer takes the package, and asks the person.
- **The installer proposes all users.** Windows then asks for an administrator at every update, which a copy for one user,
  still offered, never needs. An update keeps the kind the copy has: the record's place says which it is, and the app
  names it to the installer. After a no, the version there was opens again.
- **The installer is held, checked and started where it really is** until Windows has its answer, so nothing can put
  another file in its place meanwhile, not even by pointing a link in its path elsewhere.
- **An administrator's installer writes nothing in a folder of the person's**, which any program of theirs can turn into a
  link to somewhere else. The log of an update for all users is beside the program, and the app itself removes the note
  once it finds itself at the new version. When another account's password was given, the app isn't opened: it would open
  as theirs.
- **It never interrupts a set.** Its message stays off the workout and the mascot's screens, and an update made in the
  middle of a session waits until the app closes.
- **Only a release updates itself.** A build is told which file it is (`KARTRES_RELEASE_TARGET`); one without that is
  somebody's own build, and replacing it would undo their work.
- **An older app that meets records of a newer one** checks at once, even with
  the checks switched off: only an update can show what the other device wrote. A failed one is made again after 1, 2, 4…
  minutes, an hour at most.

## No proxy setting

The app talks to its own server, and to GitHub and GitLab to look for its own updates. It fetches nothing of anybody
else's, so there is nothing to hide the reader's address from that a visit to the release page wouldn't show. It connects
directly and ignores the system's proxy variables: a forgotten one would otherwise stop updates and syncing without a
word.

## One tap, one answer

A tap can change the screen under the finger, and a second one in the same place would answer a question nobody has
read. The shell drops a second tap within 300 ms and 24 pixels when it falls on something else (`use_page` in
`crates/ui/workspace`). Quick taps on one button, such as a stepper, all count.

## The web release

The site keeps itself in the browser (`packaging/web/sw.js`) and opens without a connection. It needs an address of its
own: whatever a page keeps is shared by every path of one address, and this one keeps the key that signs in.
