//! How hard a fight is: what a blow on the robot takes, how easily an animal staggers, how wide a
//! parry is and how eagerly animals attack.
//!
//! In a session there is no difficulty of the world. Each side of a fight follows the machine that
//! decides it: what a blow takes from a robot and how wide its parry is follow the setting of the
//! player of that robot, and the poise, the eagerness and the grit of an animal follow the setting
//! of the machine that steers it, the one that sends its pose and decides its stagger and its
//! attacks. An animal whose steering passes to another machine fights by that machine's setting
//! from then on.

use serde::{Deserialize, Serialize};

/// The difficulty of fights.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Combat {
    /// Blows hurt less, animals stagger sooner and parries are wider.
    Relaxed,
    /// The fight as it is tuned.
    #[default]
    Normal,
    /// Blows hurt more, animals hold their poise longer and parries are tighter.
    Hard,
}

impl Combat {
    /// Every step, from the easiest.
    pub const ALL: [Combat; 3] = [Self::Relaxed, Self::Normal, Self::Hard];

    /// Returns the share of the harm of a blow the robot takes, unitless.
    pub const fn taken(self) -> f32 {
        match self {
            Self::Relaxed => 0.6,
            Self::Normal => 1.0,
            Self::Hard => 1.4,
        }
    }

    /// Returns the factor the poise of animals is multiplied by, unitless.
    pub const fn poise(self) -> f32 {
        match self {
            Self::Relaxed => 0.7,
            Self::Normal => 1.0,
            Self::Hard => 1.4,
        }
    }

    /// Returns the factor the parry window is multiplied by, unitless.
    pub const fn parry(self) -> f32 {
        match self {
            Self::Relaxed => 1.5,
            Self::Normal => 1.0,
            Self::Hard => 0.75,
        }
    }

    /// Returns the name of the step, as the settings show it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Relaxed => "Relaxed",
            Self::Normal => "Normal",
            Self::Hard => "Hard",
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|step| *step == self).unwrap_or(1) as i32;
        Self::ALL[(at + dir).clamp(0, 2) as usize]
    }
}
