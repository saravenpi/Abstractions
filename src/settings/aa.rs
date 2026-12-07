//! Anti-aliasing mode of the game camera.

use serde::{Deserialize, Serialize};

/// Screen-space anti-aliasing method applied after tonemapping.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AntiAliasing {
    /// No post-process edge smoothing.
    Off,
    /// Fast approximate anti-aliasing.
    Fxaa,
    /// Subpixel morphological anti-aliasing.
    #[default]
    Smaa,
}

impl AntiAliasing {
    /// Every option in menu order, from cheapest to sharpest.
    pub const ALL: [AntiAliasing; 3] = [Self::Off, Self::Fxaa, Self::Smaa];

    /// Returns the name shown in the menu.
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Fxaa => "FXAA",
            Self::Smaa => "SMAA",
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|&step| step == self).unwrap_or(2) as i32;
        Self::ALL[(at + dir).clamp(0, 2) as usize]
    }
}
