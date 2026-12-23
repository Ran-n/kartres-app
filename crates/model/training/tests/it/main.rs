/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:40.869107
+ Revised: 	2026/12/23 15:30:58.287773
*/

//! The engine's rules, one file per rule group.

mod body;
mod cycle;
mod progress;
mod rules;
mod score;
mod sets;
mod time_off;

use kartres_training::{Feel, Kit, Rules, Scheme, SetRecord};

const BENCH: Scheme = Scheme {
    kit: Kit::Barbell,
    sets: 3,
    reps: (8, 10),
    rest_s: 150,
    rules: Rules::USUAL,
};

fn set(load_g: u32, reps: u32, target: u32, feel: Feel) -> SetRecord {
    SetRecord {
        load_g,
        reps,
        target,
        feel,
        work_s: 40,
        rest_s: 120,
    }
}
