<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:44.588399
+ Revised: 	2026/12/23 08:00:47.465852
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
