//! Which toasts show: the short messages of the HUD that say something happened.

use serde::{Deserialize, Serialize};

/// Which toasts show.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Toasts {
    /// Every toast.
    #[default]
    All,
    /// Only what the player should act on and what is rare: warnings, achievements, discoveries.
    Important,
    /// None.
    Off,
}

impl Toasts {
    /// Every step, from the most toasts.
    pub const ALL: [Toasts; 3] = [Self::All, Self::Important, Self::Off];

    /// Returns the name of the step, as the settings show it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Important => "Important",
            Self::Off => "Off",
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|step| *step == self).unwrap_or(0) as i32;
        Self::ALL[(at + dir).clamp(0, 2) as usize]
    }
}
