//! The screen shake setting: how much the camera shakes and punches. Off means no camera shake
//! at all: not the blows, the stomps, the hitstop, rough air or a crash.

use serde::{Deserialize, Serialize};

/// How much the camera shakes and punches in a fight: never, a little, or fully.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shake {
    /// No shake and no punch of the field of view.
    Off,
    /// Four tenths of the full shake, the default: felt, never sickening.
    #[default]
    Low,
    /// The full shake.
    Full,
}

impl Shake {
    /// Every step, from none.
    pub const ALL: [Shake; 3] = [Self::Off, Self::Low, Self::Full];

    /// Returns the share of the full shake the step lets through.
    pub const fn factor(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Low => 0.4,
            Self::Full => 1.0,
        }
    }

    /// Returns 0 when the step is Off and 1 otherwise: the gate of every camera shake whose own
    /// strength another setting sets, the hitstop, rough air and a crash.
    pub const fn on(self) -> f32 {
        match self {
            Self::Off => 0.0,
            Self::Low | Self::Full => 1.0,
        }
    }

    /// Returns the name of the step, as the settings show it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Low => "Low",
            Self::Full => "Full",
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|step| *step == self).unwrap_or(1) as i32;
        Self::ALL[(at + dir).clamp(0, 2) as usize]
    }
}
