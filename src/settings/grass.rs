//! How thick the grass stands near the player: the grass density setting.

use serde::{Deserialize, Serialize};

/// How many blades of grass stand near the player.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GrassDensity {
    /// Fewer blades near and far: the cheapest.
    Low,
    /// The usual count.
    #[default]
    Medium,
    /// The densest grass near the player, at more cost.
    High,
}

impl GrassDensity {
    /// Every step, from the fewest blades.
    pub const ALL: [GrassDensity; 3] = [Self::Low, Self::Medium, Self::High];

    /// Returns the name of the step, as the settings show it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|step| *step == self).unwrap_or(0) as i32;
        Self::ALL[(at + dir).clamp(0, 2) as usize]
    }
}
