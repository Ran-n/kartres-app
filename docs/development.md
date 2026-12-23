<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.588399
+ Revised: 	2026/12/23 09:11:43.587739
-->

# Development

Needs Rust (the version in `rust-toolchain.toml` installs itself), [`dx`](https://dioxuslabs.com/learn/0.7/) 0.7.10
and, for the web test, [uv](https://docs.astral.sh/uv/) and Microsoft Edge.

| To | Run |
|---|---|
| Run the desktop app | `cd crates/app/kartres && dx serve --platform desktop` |
| Run it in a browser | `cd crates/app/kartres && dx serve --platform web` |
| Run every check | `bash packaging/ci.sh` |
| Only format, lint and Rust tests | `bash packaging/ci.sh rust` |
| Only the web walk-through, keeping its pictures | `bash packaging/ci.sh web --shots <folder>` |

`KARTRES_DATA_DIR` makes the desktop app keep its data in another folder. `KARTRES_HIDDEN_WINDOW=1` keeps a debug build's
window off the screen.

For Android, set `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME`, then, in `crates/app/kartres`:
`dx build --platform android --target x86_64-linux-android` for an emulator, `aarch64-linux-android` for a phone.

The web walk-through (`tests/web/flow.py`) trains a whole session in headless Edge, on a small and a large phone
size, at night and by day. It then shows the main screens in every language. It fails on anything that overflows, on
any browser error, and when an open session is not found again after a reload.

It ignores two complaints that only a debug build served without `dx` makes: the reload socket (`_dioxus`) and the
missing tab icon.

## Android

On Windows, `.cargo/config.toml` links through `packaging/android/ndk_link.py`: `dx` 0.7.10 hands the linker Windows
paths that the NDK's clang misreads. On another system, set `CARGO_TARGET_<TRIPLE>_LINKER` to the NDK's clang.

The APK is `target/dx/kartres/debug/android/app/app/build/outputs/apk/debug/app-debug.apk`. Always name the emulator
(`adb -s emulator-5554 …`), so nothing reaches a real phone that is plugged in.

## Driving the app itself

There is no automated test for the Windows and Android apps yet. Both were walked through by hand-written scripts over
the web view's debug port:

- **Windows:** start the exe with `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<port>`, then connect
  with Playwright's `connect_over_cdp`.
- **Android:** `adb forward tcp:<port> localabstract:webview_devtools_remote_<pid>`. Playwright can't attach there
  ("Browser context management is not supported"), so take the page's `webSocketDebuggerUrl` from
  `http://127.0.0.1:<port>/json` and send `Runtime.evaluate` to it.

## Known problems

- On Android, the status and navigation bars stay grey and black over the app, also at the session's end.
- On the emulator's web view (Chrome 113), the glow behind the chosen mascot in Settings is grey instead of red: the
  `drop-shadow` with `color-mix` in `crates/ui/shared/assets/forged.css`.
