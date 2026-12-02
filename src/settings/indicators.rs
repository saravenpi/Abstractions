//! How the HUD tells a blow taken: the hit indicators setting.

use serde::{Deserialize, Serialize};

/// How strongly the HUD shows the blows the robot takes: the arcs at the edge that point where a
/// blow came from, the red edge of a heavy blow and of low health, and the crack of a broken
/// shield.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HitIndicators {
    /// Nothing shows: the sound and the robot condition corner tell a blow.
    Off,
    /// Everything shows at half its opacity.
    Subtle,
    /// Everything shows at its whole opacity.
    #[default]
    Full,
}

impl HitIndicators {
    /// Every step, from none.
    pub const ALL: [HitIndicators; 3] = [Self::Off, Self::Subtle, Self::Full];

    /// Returns the name of the step, as the settings show it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Subtle => "Subtle",
            Self::Full => "Full",
        }
    }

    /// Returns the share of their whole opacity the indicators show at, from 0 to 1.
    pub const fn strength(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Subtle => 0.5,
            Self::Full => 1.0,
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|step| *step == self).unwrap_or(2) as i32;
        Self::ALL[(at + dir).clamp(0, 2) as usize]
    }
}
