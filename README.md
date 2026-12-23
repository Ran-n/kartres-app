<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:38.354730
+ Revised: 	2026/12/23 18:23:38.244198
-->

<div align="center">

# Kartres

### The gym app that adapts as you do

You do a set, say how it felt, and Kartres works out the next one. When your results show you have adapted, your
mascot does too.

[Download](#download) · [Why Kartres?](#why-kartres) · [A session](#a-session-in-kartres) · [Privacy](#privacy-and-your-data) · [Run from source](#run-from-source) · [License](#license)

</div>

---

## Download

| On | Get |
|---|---|
| **Android** 7 or later | `kartres-X.Y.Z-android-universal.apk` from the [latest release](https://github.com/Ran-n/kartres-app/releases/latest). Open it, and allow your browser to install apps if Android asks. |
| **Windows** 10 or 11 | `kartres-X.Y.Z-windows-x86_64-setup.exe` from the [latest release](https://github.com/Ran-n/kartres-app/releases/latest). It needs no administrator. `…-portable.exe` is the same app in one file, with nothing to install. |
| **Any browser** | [kartres.breren.com](https://kartres.breren.com). Add it to the home screen to open it like an app. |

Windows may warn that it doesn't know the publisher: choose **More info**, then **Run anyway**. The Android and Windows
apps tell you when there is a new version.

<details>
<summary><b>Check a download</b></summary>

Every file has a BLAKE3 checksum (`.b3`) and a signature (`.minisig`) beside it. Check them with
[`b3sum`](https://github.com/BLAKE3-team/BLAKE3) and [`minisign`](https://jedisct1.github.io/minisign/):

```sh
b3sum --check kartres-X.Y.Z-windows-x86_64-setup.exe.b3
minisign -Vm kartres-X.Y.Z-windows-x86_64-setup.exe -P RWSVLmcuCTvk6mnQThApshQAx2MxhKAvolB3acE3e6t1nzTuvIZyO75U
```

If a release ever says it is signed with the backup key, use this one instead:
`RWQjmAw8HIOYM9SFJbHbLpQHPttuPLw9XswfN0brW1+h7Vm7KssbCdkD`.

The Android packages also carry a certificate whose SHA-256 is
`BD:99:6D:FB:BF:DA:09:EC:63:F0:41:5C:06:0A:18:29:DA:AF:9C:C0:5B:FE:5A:F4:E1:0F:EE:D7:35:E9:D0:FC`.

</details>

---

## Why Kartres?

- **One set at a time.** You only see the set you are doing, already filled in.
- **It answers your effort.** One tap says how the set felt. The weights follow your answers and your results.
- **Results decide, not attendance.** Real gains move the mascot forward. A single bad day never moves it back.
- **Made for coming back.** After weeks away, the first session is lighter.
- **Seven languages.** Galician, English, Spanish, Portuguese, French, German and Esperanto.

---

## A session in Kartres

1. The first time, you make an account, and six questions make your plan: what you train for, how many days, with what, and what hurts.
2. **Today** shows the day's first exercise and what has changed since last time. Tap **Begin**.
3. Do the set and tap **All 8 done**, or **Fewer** and how many you managed.
4. Tap how it felt, from **Felt nothing** to **Almost couldn't**. The mascot's sound tells you how the set went.
5. Rest while the ring empties. A sound says when it is over.
6. After the last set, the mascot plays the result: **Charged**, **Held**, a step back, or **Adapted**.

---

## Privacy and your data

- **Your training is kept in your account**, and follows you to any device. It asks for a username and a password, never an e-mail.
- **It works without a connection.** What you train goes to your account once there is one.
- **It is yours.** Settings › Account downloads all of it, or deletes it for good.

The details are in the [privacy page](PRIVACY.md) ([en galego](PRIVACY.gl.md)).

---

## Run from source

Install [Rust](https://rustup.rs) and [`dx`](https://dioxuslabs.com/learn/0.7/) 0.7.10, then:

```sh
git clone https://github.com/Ran-n/kartres-app.git
cd kartres-app/crates/app/kartres
dx serve --platform desktop
```

More in the [development guide](docs/development.md).

---

## Contributing

Contributions are welcome: [CONTRIBUTING.md](CONTRIBUTING.md) explains how. Contributors are recorded in
[CONTRIBUTORS](CONTRIBUTORS), which is also the license's revenue-share record.

---

## Technical details

| Document | What's in it |
|---|---|
| [Development](docs/development.md) | Running, testing and building |
| [Design decisions](docs/design-decisions.md) | How it is built, and why |
| [Changelog](CHANGELOG.md) | What changed |

**Built with** Rust and Dioxus. **Credits:** the Grenze and Spectral typefaces, SIL Open Font License 1.1.

---

## License

[PayBack License (PBL) v2.0](LICENSE)

---

<div align="center">

<a href="https://breren.com"><img src="assets/breren-logo.svg" width="56" alt="Breren"></a>

Made by **[Breren](https://breren.com)**

</div>
