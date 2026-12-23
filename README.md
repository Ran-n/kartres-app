<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:38.354730
+ Revised: 	2026/12/23 09:11:43.619435
-->

<div align="center">

# Kartres

### The gym app that adapts as you do

You do a set, say how it felt, and Kartres works out the next one. When your results show you have adapted, your
mascot does too.

[Why Kartres?](#why-kartres) · [A session](#a-session-in-kartres) · [Privacy](#privacy-and-your-data) · [Run from source](#run-from-source) · [License](#license)

</div>

> [!NOTE]
> Early development. The workout itself works, on a fixed push, pull and legs plan. There are no releases, accounts or
> personal plans yet. See the [changelog](CHANGELOG.md).

---

## Why Kartres?

- **One set at a time.** You only see the set you are doing, already filled in.
- **It answers your effort.** One tap says how the set felt. The weights follow your answers and your results.
- **Results decide, not attendance.** Real gains move the mascot forward. A single bad day never moves it back.
- **Made for coming back.** After weeks away, the first session is lighter.
- **Seven languages.** Galician, English, Spanish, Portuguese, French, German and Esperanto.

---

## A session in Kartres

1. **Today** shows the day's first exercise and what has changed since last time. Tap **Begin**.
2. Do the set and tap **All 8 done**, or **Fewer** and how many you managed.
3. Tap how it felt, from **Felt nothing** to **Almost couldn't**. The mascot's sound tells you how the set went.
4. Rest while the ring empties. A sound says when it is over.
5. After the last set, the mascot plays the result: **Charged**, **Held**, a step back, or **Adapted**.

---

## Privacy and your data

- **Your sessions stay on your device.** This version sends nothing over the network.
- **There is no backup yet.** Uninstalling the Android app, or clearing the browser's data for the site, deletes them.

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
