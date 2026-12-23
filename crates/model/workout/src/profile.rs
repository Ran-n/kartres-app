/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 13:14:42.691554
+ Revised: 	2026/12/23 13:14:42.691554
*/

//! What the person answered in onboarding.

use serde::{Deserialize, Serialize};

/// What they train for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    /// Bigger muscles.
    Muscle,
    /// Heavier lifts.
    Strength,
    /// Losing fat while keeping muscle.
    FatLoss,
    /// Being fit.
    Fitness,
}

/// How long they have trained.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Experience {
    /// Never, or hardly.
    New,
    /// Some months.
    Some,
    /// Years.
    Years,
}

/// What they train with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Equipment {
    /// Bars, machines and dumbbells.
    Gym,
    /// Dumbbells at home.
    Dumbbells,
    /// Nothing but the body.
    Body,
}

/// A part of the body that hurts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Area {
    /// The shoulders.
    Shoulders,
    /// The elbows.
    Elbows,
    /// The wrists.
    Wrists,
    /// The lower back.
    LowerBack,
    /// The knees.
    Knees,
}

impl Goal {
    /// Every goal, as onboarding lists them.
    pub const ALL: [Self; 4] = [Self::Muscle, Self::Strength, Self::FatLoss, Self::Fitness];
}

impl Experience {
    /// Every answer, as onboarding lists them.
    pub const ALL: [Self; 3] = [Self::New, Self::Some, Self::Years];
}

impl Equipment {
    /// Every kind, as onboarding lists them.
    pub const ALL: [Self; 3] = [Self::Gym, Self::Dumbbells, Self::Body];
}

impl Area {
    /// Every area, as onboarding lists them.
    pub const ALL: [Self; 5] = [
        Self::Shoulders,
        Self::Elbows,
        Self::Wrists,
        Self::LowerBack,
        Self::Knees,
    ];
}

/// The answers a plan is made from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    /// What they train for.
    pub goal: Goal,
    /// The days a week they can train.
    pub days: u8,
    /// How long they have trained.
    pub experience: Experience,
    /// What they train with.
    pub equipment: Equipment,
    /// Where it hurts.
    pub sore: Vec<Area>,
}

impl Profile {
    /// The days a week a plan can be made for.
    pub const DAYS: std::ops::RangeInclusive<u8> = 2..=6;
}
