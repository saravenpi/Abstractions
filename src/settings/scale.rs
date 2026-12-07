//! Internal render scale of the 3D view relative to the window.

use serde::{Deserialize, Serialize};

/// Resolution multiplier for the 3D render target before upscaling to the window.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderScale {
    /// Half width and height of the window.
    Half,
    /// Three-quarter width and height of the window.
    #[default]
    ThreeQuarter,
    /// Full native physical window resolution.
    Native,
}

impl RenderScale {
    /// Every option in menu order, from cheapest to sharpest.
    pub const ALL: [RenderScale; 3] = [Self::Half, Self::ThreeQuarter, Self::Native];

    /// Returns the linear dimension scale factor relative to the window.
    pub fn factor(self) -> f32 {
        match self {
            Self::Half => 0.5,
            Self::ThreeQuarter => 0.75,
            Self::Native => 1.0,
        }
    }

    /// Returns the name shown in the menu.
    pub fn name(self) -> &'static str {
        match self {
            Self::Half => "50%",
            Self::ThreeQuarter => "75%",
            Self::Native => "100%",
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|&step| step == self).unwrap_or(2) as i32;
        Self::ALL[(at + dir).clamp(0, 2) as usize]
    }
}
