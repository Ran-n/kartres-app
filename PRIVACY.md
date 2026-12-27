<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:31:37.253405
+ Revised: 	2026/12/27 11:53:35.376683
-->

# What Kartres keeps about you

Effective 24 December 2026, for the Kartres app on Android, Windows and the web, and its account server. Also in
[Galician](PRIVACY.gl.md).

Kartres has no ads, no analytics and no tracking, and sells or gives your data to nobody.

## In your account, on the server

- Your username, and a fingerprint of your password and of your recovery code. Neither can be read back.
- The names of the devices signed in, such as "Kartres on Android", and when each was last used.
- What you train and write down: your answers about your goal, your experience and where it hurts, your plans, your sets
  and how they felt, and your body weight and cardio if you log them. Some of this is about your health. It is kept only
  to give it back to you on your devices.
- Your settings, such as the theme and the mascot.
- If you subscribe: whether you are subscribed, until when, and the customer number Stripe gives you. You pay on
  Stripe's own page, so your card and your name never reach Kartres. [Stripe's policy](https://stripe.com/privacy)
  covers what it keeps.

No e-mail, name, age or place is asked for. To stop people guessing passwords, the server counts failed attempts by
username and by network address for 15 minutes, and new accounts by network address for a day, in memory only. Its log
of what went wrong names accounts by a number, never by username, and holds nothing you wrote.

The server is run by the developer, in the European Union. Its traffic goes through Cloudflare, which carries it
encrypted from you and encrypted to the server, but opens it on the way to pass it on, so it sees your network address
and could see the rest.

## On your device

The same training and settings, so the app works without a connection, and the key that keeps you signed in. Signing out
removes the training and the key. The settings, such as the language and the theme, stay on the device until you remove
the app or clear its data.

The web app comes from GitHub Pages, so GitHub sees the network address of whoever opens it.

## What you can do

In Settings › Account:

- **Download my data** gives you everything the server holds, as a file.
- **Delete account** deletes all of it from the server and the training from the device at once, and ends a paid subscription. The server's
  nightly backups, which only the service itself can read, keep it up to 14 days more.

Without an account, nothing you write leaves your device. The app still asks the account server every half minute whether
it can be reached, which shows it and Cloudflare your network address.

## Updates

Each time they start, and every hour while they are open, the Windows and Android apps ask GitHub and GitLab which version
is the latest, and fetch a new one only when you say so. They ask again after 15 minutes when a check failed or a new
version has no file for your system yet, and at once, and within minutes of a failure, when another of your devices has a
newer Kartres. Like any visit to them, that shows them your network address; nothing about you is sent. Settings › Updates
turns these checks off, except in two cases, where the message is the only way to update: until you have signed in and
have a plan, and when another of your devices has a newer Kartres. A copy you built yourself never asks, nor does the web
app.

## Questions

Write to [ran.hash@proton.me](mailto:ran.hash@proton.me). If you think your data is handled badly, you can also complain
to your country's data protection authority (in Spain, the [AEPD](https://www.aepd.es)).
