//! The flashes setting: whether anything may cover the whole picture at once, the white flash
//! of a blow, the red pulse of a heavy one or the black dropout of a hurt head.

use serde::{Deserialize, Serialize};

/// How the flashes of a fight are drawn.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Flashes {
    /// No flash and no dropout covers the picture, and the marks of a blow are dimmer.
    Reduced,
    /// The white flash of a crushing blow, a parry and a kill, at most three a second.
    #[default]
    Full,
}

impl Flashes {
    /// Every step, from the calmest.
    pub const ALL: [Flashes; 2] = [Self::Reduced, Self::Full];

    /// Returns whether a flash or a dropout may cover the whole picture.
    pub const fn covers(self) -> bool {
        matches!(self, Self::Full)
    }

    /// Returns the name of the step, as the settings show it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Reduced => "Reduced",
            Self::Full => "Full",
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|step| *step == self).unwrap_or(1) as i32;
        Self::ALL[(at + dir).clamp(0, 1) as usize]
    }
}
