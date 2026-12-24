/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:42.749753
+ Revised: 	2026/12/24 13:47:22.278275
*/

//! What the app can ask of the mascot, and the vibration that goes with it.

use dioxus::prelude::*;
use kartres_training::{Cycle, Move, SetReward};
use kartres_ui_shared::MascotChoice;
use kartres_workout::Session;
use serde::Serialize;

#[derive(Serialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Command<'a> {
    Awake {
        level: u32,
        step: u32,
        length: u32,
        note: &'a str,
    },
    Move {
        level: u32,
        step: u32,
        length: u32,
        #[serde(rename = "move")]
        movement: Move,
        word: &'a str,
        note: &'a str,
    },
    Set {
        tier: &'static str,
    },
    Sound {
        on: bool,
    },
    Wake,
}

fn send(command: &Command<'_>) {
    match serde_json::to_string(command) {
        Ok(json) => run(&format!(
            "document.getElementById('mascot')?.contentWindow?.postMessage({json}, '*');"
        )),
        Err(err) => tracing::error!(%err, "a mascot command could not be written"),
    }
}

fn run(script: &str) {
    // nothing is awaited: the page runs the script on its own
    let _ = document::eval(script);
}

fn vibrate(pattern: &str) {
    run(&format!("navigator.vibrate && navigator.vibrate({pattern});"));
}

/// Whether the mascot sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// It does.
    On,
    /// It is silent.
    Off,
}

/// Lets the mascot sound later: browsers only open sound from a tap, so the button that begins a session calls it.
pub fn wake() {
    send(&Command::Wake);
}

/// Switches the mascot's sounds on or off.
pub fn sound(sound: Sound) {
    send(&Command::Sound { on: sound == Sound::On });
}

/// Rewards a finished set, by its tier.
pub fn reward_set(reward: SetReward) {
    let (tier, buzz) = match reward {
        SetReward::Soft => ("soft", "[20]"),
        SetReward::Full => ("full", "[45]"),
        SetReward::Beyond => ("beyond", "[45, 70, 110]"),
    };
    send(&Command::Set { tier });
    vibrate(buzz);
}

/// Says the rest is over.
pub fn rest_is_over() {
    send(&Command::Set { tier: "soft" });
    vibrate("[180, 90, 180]");
}

/// Brings a newly chosen mascot to life where `cycle` stands, with `note` under it once it is still. Choosing one builds the frame again,
/// so the command waits for the frame of `mascot` to be ready.
pub fn awaken(mascot: MascotChoice, cycle: Cycle, note: &str) {
    let Cycle { level, step, length } = cycle;
    let command = Command::Awake {
        level,
        step,
        length,
        note,
    };
    let Ok(json) = serde_json::to_string(&command) else {
        return tracing::error!("the mascot could not be woken");
    };
    let voice = mascot.voice();
    run(&format!(
        "let left = 200;
         const waiting = setInterval(() => {{
           if (left-- === 0) clearInterval(waiting);
           const frame = document.getElementById('mascot')?.contentWindow;
           if (!frame?.mascotReady || frame.KARTRES.mascot !== '{voice}') return;
           clearInterval(waiting);
           frame.postMessage({json}, '*');
         }}, 50);"
    ));
}

/// Plays a finished session's result: the mascot stands where it stood, then moves. `word` lands on the figure with
/// the move, and `note` shows under it once all is still.
pub fn finish_session(session: &Session, word: &str, note: &str) {
    let before = session.before;
    // an adaptation fills the cycle at the step just won, whatever the forecast said
    let length = if session.movement == Move::Adapted {
        before.step + 1
    } else {
        session.after.length
    };
    send(&Command::Move {
        level: before.level,
        step: before.step,
        length,
        movement: session.movement,
        word,
        note,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_written_as_the_frame_reads_them() {
        let command = Command::Move {
            level: 2,
            step: 3,
            length: 9,
            movement: Move::Charged,
            word: "Charged",
            note: "",
        };
        assert_eq!(
            serde_json::to_string(&command).expect("json"),
            r#"{"cmd":"move","level":2,"step":3,"length":9,"move":"charged","word":"Charged","note":""}"#
        );
        assert_eq!(
            serde_json::to_string(&Command::Wake).expect("json"),
            r#"{"cmd":"wake"}"#
        );
    }
}
