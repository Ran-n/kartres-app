<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:24:04.230768
+ Revised: 	2026/12/27 11:41:55.924205
-->

# User guide

[README](../README.md) · **User guide** · [Development guide](development.md) · [Design decisions](design-decisions.md)

What Kartres does, screen by screen. If you have just installed it, begin with [Your account](#your-account).

[Your account](#your-account) · [Your plan](#your-plan) · [Training](#training) · [The mascot](#the-mascot) · [History](#history) · [Settings](#settings) · [Subscription](#the-subscription) · [Pro mode](#pro-mode) · [Updates](#updates) · [Troubleshooting](#troubleshooting) · [Help](#help)

## Your account

Kartres asks for a username and a password of at least 10 characters. It then shows a **recovery code**, once. Keep it
somewhere safe: it is the only way back in if you forget the password.

To train on another device, tap **I have an account** there. Your training, your plan and your settings follow you.

With no connection you can tap **Start now** and make the account later. What you train meanwhile goes to it then.

## Your plan

Six questions make it: what you train for, how many days a week (2 to 6), how long you have trained, what you train
with, what hurts, and which mascot goes with you. The week then shows each day, and which exercises were changed or left
out so they don't hurt.

To change it, use **Settings › Your plan**, which asks again without losing the strength you have won.

## Training

**Today** shows the first exercise. If you slept badly or are ill, switch on **Rough day**: the session can win
something, but it won't count against you.

- **The first time you do an exercise** it asks whether you know your weight. **I know it** starts there; **Find it with
  me** starts light and climbs set by set until one is hard.
- **Each set** is already filled in. Change its weight or its reps if you need to, then tap **All done**, or **Fewer** and
  how many you did.
- **How it felt** decides the next set. "Felt nothing" adds weight; fewer reps than the exercise asks for take some off.
- **Rest** counts down by itself. **+30 s** gives you longer, **Skip** goes on. The sound at
  the end needs the screen on.
- If you close the app half way, **Continue** takes you back to the same set.

Reach the top of an exercise's reps and its weight goes up. Fail it two sessions in a row and it comes down a tenth. After
more than three weeks away, the first session of every exercise is lighter, and what you lift then is your new starting
point.

## The mascot

It sounds after each set, and plays the session's result at the end:

| It says | Because |
|---|---|
| **Charged** | You got stronger: it moves one step on |
| **Held** | You were about as strong as last time |
| One step back | You were clearly weaker two sessions in a row |
| **Adapted** | The main lift of every training day has adapted: you go up a level, and some exercises give way to harder ones |
| **Regressed** | The lifts that earned your last level have fallen back, twice in a row: you lose it |

Days without training never take a level away. Tap the screen to leave.

## History

Every session with its sets, the strength of each exercise over time, your levels (**See it again** plays the moment),
your body weight and your cardio. **Remove** takes an entry out after a second tap.

## Settings

Language, theme, mascot, and sound and vibration. The language is the flag: tap it and choose from the list. It is also in
the top right corner of the first screens. **Account** changes your password, shows and signs out your devices,
downloads your data and deletes the account. **Sign out** takes your training off the device; it stays in your account.

## The subscription

It adds nine mascots, the mascot's colour, Roman numerals, three more ways to show your level, and Pro mode. It isn't open
yet. When a subscription ends, everything you wrote stays and the mascot goes back to a free one.

## Pro mode

Write your own days and exercises, and set every number: sets, reps, rest, how much to add, how often you must reach the
top before an exercise adapts, and how many failures ease it off. The first exercise of each day decides the cycle.

**Paste a coach's plan** reads text with a line for each day and an exercise a line:

```
Torso
Bench press 4x6-8 2 min 70 kg
Sled push 3x20 45 s

Legs
Squat 5x5
```

Each exercise goes once in a day, and a routine has at most 14 days; Kartres names what it left out. Check what it read,
then **Save the routine**. Answering the plan's questions again replaces your routine, after asking.

## Updates

The Android and Windows apps look for a new version each time they start, and every hour while they are open, and say when
there is one. **Settings › Updates** checks at once, or stops the checks they make by themselves. Before you sign in,
where Settings can't be opened, they check anyway. The web app updates itself.

## Troubleshooting

| You see | What to do |
|---|---|
| Windows says it doesn't know the publisher | Choose **More info**, then **Run anyway** |
| "Kartres needs Microsoft Edge WebView2" | Press OK, get the Evergreen Bootstrapper from Microsoft, then open Kartres again |
| "Allow Kartres to install apps" | Allow it in the Android settings that open, go back, and tap **Update** again |
| "Not saved yet" in Settings › Account | Nothing is lost: it goes up when there is a connection |
| "Sign in again to go on saving" | Sign in with the same username; what you trained meanwhile is kept |
| "Couldn't save on this device" | Free some space. Kartres keeps trying while it is open |
| "The server didn't take it" | Nothing is lost: Kartres tries again by itself. If it lasts for days, report it |
| "Too many tries" | Wait the minutes it says |
| "The installer … stopped before it finished" | When Kartres is installed for everybody, Windows asks for an administrator at each update: say yes to it. Otherwise try again; if it stops again, report it with the log it names |
| No sound | Look at **Settings › Sound and vibration** and at the volume. A browser gives no sound before your first tap |

## Help

Report a problem [on GitHub](https://github.com/Ran-n/kartres-app/issues) or
[on GitLab](https://gitlab.com/Ran-n/kartres-app/-/issues), with the version from Settings › About.
