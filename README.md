<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:38.354730
+ Revised: 	2026/12/24 20:02:26.063289
-->

<div align="center">

<img src="packaging/icons/icon.png" width="150" alt="The Kartres logo: a barbell woven as one Celtic ribbon, rising from light to heavy">

# Kartres

### The gym app that adapts as you do

You do a set, say how it felt, and Kartres works out the next one. When your results show you have adapted, your
mascot does too.

<a href="https://github.com/Ran-n/kartres-app/releases/latest"><img src="assets/badges/download.svg" alt="Download Kartres" height="40"></a>

[![GitHub releases](assets/badges/github-releases.svg)](https://github.com/Ran-n/kartres-app/releases)
[![GitLab releases](assets/badges/gitlab-releases.svg)](https://gitlab.com/Ran-n/kartres-app/-/releases)

[![Latest version](https://img.shields.io/github/v/release/Ran-n/kartres-app?label=version&style=flat-square)](https://github.com/Ran-n/kartres-app/releases/latest)
[![Runs on Android, Windows and the web](assets/badges/platforms.svg)](#download-and-install)
[![Seven languages](assets/badges/languages.svg)](#questions)
[![License: PBL v2.1](assets/badges/license.svg)](LICENSE)

<img src="assets/screenshots/set.svg" alt="A set on a phone: its weight and its reps in large numbers, with buttons to change them and one to say it is done" width="31%">
<img src="assets/screenshots/felt.svg" alt="How did it feel? Five answers, from Felt nothing to Almost couldn’t" width="31%">
<img src="assets/screenshots/end.svg" alt="The end of a session: the wheel mascot, turned one step, with the word Charged" width="31%">

[Why Kartres?](#why-kartres) · [A closer look](#a-closer-look) · [A session](#a-session-in-kartres) · [Download](#download-and-install) · [Privacy](#privacy-and-your-data) · [Questions](#questions) · [Run from source](#run-from-source)

</div>

---

## Why Kartres?

Most gym apps are notebooks: they keep what you did and leave the thinking to you. Kartres decides the next set from the
one you just did, and the next months from your results.

- **One set at a time.** You only see the set you are doing, already filled in.
- **It answers your effort.** One tap says how the set felt. The weights follow your answers and your results.
- **Results decide, not attendance.** Real gains move the mascot forward. A single bad day never moves it back.
- **Made for coming back.** After weeks away, the first session is lighter.
- **A plan around you.** Six questions make it, for a gym, dumbbells at home or your body alone, and it avoids what hurts.
- **Seven languages.** Galician, English, Spanish, Portuguese, French, German and Esperanto.

---

## A closer look

<table>
  <tr>
    <td width="25%" valign="top"><img src="assets/screenshots/week.svg" alt="The week in short: each training day with its main lifts" width="100%"><br><b>Your week</b><br>The plan your answers made.</td>
    <td width="25%" valign="top"><img src="assets/screenshots/history-strength.svg" alt="A line for each exercise, with its strength over the months" width="100%"><br><b>Your history</b><br>Sessions, strength, levels, body weight and cardio.</td>
    <td width="25%" valign="top"><img src="assets/screenshots/settings-mascots.svg" alt="The mascots in Settings, drawn in threes" width="100%"><br><b>Your mascot</b><br>Each has its own sounds and its own way to adapt.</td>
    <td width="25%" valign="top"><img src="assets/screenshots/pro-numbers.svg" alt="Pro mode: the sets, reps, rest and steps of a bench press" width="100%"><br><b>Pro mode</b><br>Your own routine, or your coach’s, with every number to set.</td>
  </tr>
</table>

Training, the plans, the history and two mascots are free. An optional monthly subscription adds nine more mascots,
their colours and other ways to show your level, and Pro mode. Subscribing isn’t open yet.

---

## A session in Kartres

1. **Today** shows the day's first exercise and what has changed since last time. Tap **Begin**.
2. Do the set and tap **All 8 done**, or **Fewer** and how many you managed.
3. Tap how it felt, from **Felt nothing** to **Almost couldn't**. The mascot's sound tells you how the set went.
4. Rest while the ring empties. A sound says when it is over, as long as the screen is on.
5. After the last set, the mascot plays the result: **Charged**, **Held**, a step back, or **Adapted**.

---

## Download and install

Every version is on [GitHub](https://github.com/Ran-n/kartres-app/releases/latest) and
[GitLab](https://gitlab.com/Ran-n/kartres-app/-/releases).

| On | Get |
|---|---|
| **Android** 7 or later | **`kartres-X.Y.Z-android-universal.apk`**. Open it, and allow your browser to install apps if Android asks. |
| **Windows** 10 or 11 | **`kartres-X.Y.Z-windows-x86_64-setup.exe`, the installer.** It installs for everybody on the computer and asks for an administrator; choose "only for me" to do without. `…-portable.exe` is the same app in one file, with nothing to install. |
| **Any browser** | [kartres.breren.com](https://kartres.breren.com). Add it to the home screen to open it like an app. |

The Android and Windows apps tell you when there is a new version, and install it when you say so. Your training and
settings stay.

> [!NOTE]
> The app isn't code-signed for Windows, which may say it doesn't know the publisher: choose **More info**, then
> **Run anyway**.

<details>
<summary><b>Check that a download is genuine</b></summary>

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

## Getting started

1. Install Kartres, or open it in a browser.
2. **Create an account**: a username and a password, no e-mail. Keep the **recovery code** it shows you: it is the only
   way back in if you forget the password.
3. Answer six questions: what you train for, how many days, for how long you have trained, with what, what hurts, and
   which mascot goes with you.
4. Look at your week and tap **Begin**, or **Later** if you aren't at the gym.

The [user guide](docs/user-guide.md) explains the rest.

---

## Privacy and your data

- **No ads, no analytics, no tracking.** Your data is never sold or given away.
- **Your training is kept in your account**, and follows you to any device. It asks for no e-mail.
- **It works without a connection.** What you train goes to your account once there is one.
- **It is yours.** Settings › Account downloads all of it, or deletes it for good.

The details are in the [privacy page](PRIVACY.md) ([en galego](PRIVACY.gl.md)).

---

## Questions

<details>
<summary><b>Is it free?</b></summary>

Yes, to train with. A subscription, once it opens, will add mascots and Pro mode. The code can be read, changed and used
for free for anything non-commercial; making money with it means sharing some of it, as the [license](LICENSE) says.
</details>

<details>
<summary><b>Do I need an account?</b></summary>

Yes, so your training isn't lost with your phone. Without a connection you can start at once and make it later.
</details>

<details>
<summary><b>Is there an iPhone app?</b></summary>

No. The web app opens in the iPhone's browser, but it isn't tested there.
</details>

<details>
<summary><b>Can I bring my own routine?</b></summary>

With Pro mode, part of the subscription: write it, or paste your coach's plan as text.
</details>

<details>
<summary><b>I forgot my password</b></summary>

Tap **I forgot my password** and give your recovery code. Without the code nobody can open the account, because there is
no e-mail to send another to.
</details>

<details>
<summary><b>What does the name mean?</b></summary>

It is an invented word from two Celtic roots: *kar*, the rock in the way, and *tres*, stronger.
</details>

<details>
<summary><b>How do I report a problem?</b></summary>

[Open an issue on GitHub](https://github.com/Ran-n/kartres-app/issues) or
[on GitLab](https://gitlab.com/Ran-n/kartres-app/-/issues). [CONTRIBUTING.md](CONTRIBUTING.md#reporting-bugs) says what to
include.
</details>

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
| [User guide](docs/user-guide.md) | Everything the app does, and what to do when it doesn’t |
| [Development guide](docs/development.md) | Running, testing, building and releasing |
| [Design decisions](docs/design-decisions.md) | How it is built, and why |
| [Contributing](CONTRIBUTING.md) | How to report a problem or send a change |
| [Changelog](CHANGELOG.md) | What changed |
| [Contributors](CONTRIBUTORS) | Who made it, and the revenue-share record |

**Built with** Rust and [Dioxus](https://dioxuslabs.com).

**Credits:** the Grenze and Spectral typefaces (SIL Open Font License 1.1); Dioxus (MIT or Apache-2.0), two parts of
which are kept here with small changes, in `vendor/`; badges made with [shields.io](https://shields.io), with logos from
[Simple Icons](https://simpleicons.org) (CC0). The licenses of everything inside the app are in Settings › About.

---

## License

[PayBack License (PBL) v2.1](LICENSE): free for personal and any other non-commercial use; whoever makes money with it
shares part of it with the people who made it.

---

<div align="center">

<a href="https://breren.com"><img src="assets/breren-logo.svg" width="56" alt="Breren"></a>

Made by **[Breren](https://breren.com)**

</div>
