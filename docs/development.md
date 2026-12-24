<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.588399
+ Revised: 	2026/12/24 12:39:47.588122
-->

# Development

[README](../README.md) · [User guide](user-guide.md) · **Development guide** · [Design decisions](design-decisions.md)

How to run, test, build and release Kartres. Start with the table below; `bash packaging/ci.sh` is all a change needs
before a pull request.

[Android](#android) · [Driving the app itself](#driving-the-app-itself) · [README pictures](#readme-pictures) · [Releases](#releases)

The code is on GitHub (`https://github.com/Ran-n/kartres-app.git`, `git@github.com:Ran-n/kartres-app.git`) and GitLab
(`https://gitlab.com/Ran-n/kartres-app.git`, `git@gitlab.com:Ran-n/kartres-app.git`).

Needs Rust (the version in `rust-toolchain.toml` installs itself), [`dx`](https://dioxuslabs.com/learn/0.7/) 0.7.10
and, for the web test, [uv](https://docs.astral.sh/uv/) and Playwright's own Chromium
(`uv run --no-project --with playwright playwright install --only-shell chromium`). Don't point the test at an installed Edge:
on Windows 10, starting it from a script has crashed the whole PC.

| To | Run |
|---|---|
| Run the desktop app | `cd crates/app/kartres && dx serve --platform desktop` |
| Run it in a browser | `cd crates/app/kartres && dx serve --platform web` |
| Run every check | `bash packaging/ci.sh` |
| Only format, lint, Rust tests and `cargo audit` | `bash packaging/ci.sh rust` |
| Only the Python scripts' lint | `bash packaging/ci.sh scripts` |
| Only the web walk-through, keeping its pictures | `bash packaging/ci.sh web --shots <folder>` |

Run every check before each push to `main`: GitHub runs them only for pull requests, or by hand with
`gh workflow run ci.yml --ref <branch>`.

A debug build looks for the account server (`kartres-server`) at `http://127.0.0.1:8092`; `KARTRES_SERVER` sends it
elsewhere, and on the web the `kartres-server` key of the page's `localStorage` does. A release build only talks to
`api.kartres.breren.com`.

`KARTRES_DATA_DIR` makes the desktop app keep its data in another folder. `KARTRES_HIDDEN_WINDOW=1` keeps a debug build's
window off the screen.

For Android, set `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME`, then, in `crates/app/kartres`:
`dx build --platform android --target x86_64-linux-android` for an emulator, `aarch64-linux-android` for a phone.

The web walk-through (`tests/web/flow.py`) makes an account with a stand-in server (`tests/web/account_server.py`),
answers onboarding and trains a whole session in headless Chromium, on a small
phone at night and a large one by day, both at the same time. The small one also makes a new plan with the body alone.
It then signs in on a second device, starts without a connection, looks at the history of an account with months of training (`veteran.py`), and shows
onboarding, the account and the main screens
in every language. It fails on anything that overflows, on any browser
error, and when an open session is not found again after a reload.

It ignores two complaints that only a debug build served without `dx` makes: the reload socket (`_dioxus`) and the
missing tab icon.

When a dependency changes, `bash packaging/licences/make.sh` writes the third-party licences that About offers again. It
needs `cargo install cargo-about --locked`.

## README pictures

`uv run --no-project --with playwright --with pillow python packaging/readme_pictures.py` walks the web build with the
test's own steps, by night and by day, and writes `assets/screenshots/`. Run it when one of those screens changes. The
badges in `assets/badges/` are shields.io's own files, saved once.

## Android

Permissions go in `packaging/android/AndroidManifest.xml`: `dx` ignores the ones in `Dioxus.toml` when it is given a
manifest.

On Windows, `.cargo/config.toml` links through `packaging/android/ndk_link.py`: `dx` 0.7.10 hands the linker Windows
paths that the NDK's clang misreads. On another system, set `CARGO_TARGET_<TRIPLE>_LINKER` to the NDK's clang.

The APK is `target/dx/kartres/debug/android/app/app/build/outputs/apk/debug/app-debug.apk`. Always name the emulator
(`adb -s emulator-5554 …`), so nothing reaches a real phone that is plugged in.

32-bit ARM phones need a patched copy of Dioxus's asset crate, `vendor/manganis`; its `PATCHED.md` says what changed and
what to do when Dioxus is upgraded. `vendor/dioxus-desktop` is a patched copy too, of the part that opens the window:
it uses newer window and web view crates, free of the security advisories the published one brings in.

## Driving the app itself

The updater has a test in the real Windows app: `uv run --no-project --with blake3 --with playwright python
tests/desktop/update.py` builds two versions, serves the newer one from this computer, and lets a portable and an
installed copy update themselves. It refuses to run where Kartres is installed.
`tests/android/update.py emulator-5580` does the same with the Android app, on the emulator named.
`tests/desktop/letters.py`, run the same way, types fast in the Windows app and expects every letter there.
`uv run --no-project python tests/android/units.py emulator-5580` runs the tests of the storage and updater crates on
Android itself, where Rust lacks some of what a computer has.

Other walks through the Windows and Android apps go by hand, over the web view's debug port:

- **Windows:** start the exe with `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<port>`, then connect
  with Playwright's `connect_over_cdp`.
- **Android:** `adb forward tcp:<port> localabstract:webview_devtools_remote_<pid>`. Playwright can't attach there
  ("Browser context management is not supported"), so take the page's `webSocketDebuggerUrl` from
  `http://127.0.0.1:<port>/json` and send `Runtime.evaluate` to it.

## Releases

A release has seven files, each with a BLAKE3 checksum (`.b3`) and a signature (`.minisig`) beside it. Their names come
from one place, `ReleaseFile` in `crates/platform/updater/src/target.rs`; `cargo run -p kartres-sign -- names` lists them.

| Made by | Files |
|---|---|
| The `release` workflow, on a tag | `…-windows-x86_64-setup.exe`, `…-windows-x86_64-portable.exe`, `…-web.zip` |
| The maintainer's computer | `…-android-universal.apk`, and one for each of `arm64-v8a`, `armeabi-v7a` and `x86_64` |

Running the workflow by hand on `main` rehearses it all but the draft. The build scripts work the same on any Windows
computer:

```sh
uv run --no-project --with blake3 python packaging/windows/build.py                    # needs Inno Setup 6
python packaging/windows/test_installer.py                                             # needs Kartres not installed
uv run --no-project --with blake3 --with pillow python packaging/web/build.py
uv run --no-project --with playwright python tests/web/release.py
uv run --no-project --with blake3 --with pillow python packaging/android/build.py      # needs the Android key
```

`KARTRES_ANDROID_TEST_KEY=1` signs an Android package with the SDK's debug key, for a try on an emulator; naming a
processor (`… build.py x86_64`) builds only its package.

To release:

1. Set `version` in `Cargo.toml` and give the changelog's section its number and date.
2. Run `bash packaging/ci.sh`, `tests/desktop/letters.py`, `tests/desktop/update.py`, `tests/android/units.py` and
   `tests/android/update.py`, commit, and push the commit and the tag `vX.Y.Z` to every
   remote. The workflow builds and tries the Windows files, and drafts a release.
3. From the tag's checkout, build the Android packages. Install one over the last release on an emulator.
4. Download the draft's files into `dist/`. For each, run `b3sum --check` on its `.b3` and
   `gh attestation verify <file> -R Ran-n/kartres-app`: never sign one that fails.
5. `uv run --no-project --with blake3 python packaging/release_files.py sign dist/*.exe dist/*.apk dist/*.zip`
6. `python packaging/release_notes.py vX.Y.Z notes.md`, then
   `python packaging/publish.py --repo kartres-app --tag vX.Y.Z --title "Kartres X.Y.Z" --notes notes.md dist/*.exe dist/*.apk dist/*.zip`.
   GitHub's draft goes public once GitLab holds every file too: the app asks those two.
7. `python packaging/web/publish.py dist/kartres-X.Y.Z-web.zip` puts that zip on the site. The site itself was made once,
   with `gh api -X POST repos/Ran-n/kartres-app/pages -f 'source[branch]=pages' -f 'source[path]=/'`, and its domain and
   HTTPS set in the repository's Pages settings.

### Keys

None of them is ever in the repository or in CI. Their holder keeps them in `~/.release-keys`, encrypted to their GPG key:

- **The release key** signs every file of the app and of `kartres-server`. The app and the README carry its public half,
  and that of a backup key kept apart, for the day the first is lost.
- **The Android key** signs the packages. Android takes an update only from the key the app was installed with, so
  without it every phone would have to uninstall.
