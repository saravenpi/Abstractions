//! How the thing the crosshair aims at is outlined: the soft white halo around what the interact
//! key would use.

use serde::{Deserialize, Serialize};

/// How strongly the aimed thing is outlined.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Outline {
    /// No outline: the prompt line alone names what is aimed at.
    Off,
    /// A thin, soft halo about one game pixel wide.
    #[default]
    Subtle,
    /// A halo about two game pixels wide, nearly opaque.
    Strong,
}

impl Outline {
    /// Every step, from none.
    pub const ALL: [Outline; 3] = [Self::Off, Self::Subtle, Self::Strong];

    /// Returns the name of the step, as the settings show it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Subtle => "Subtle",
            Self::Strong => "Strong",
        }
    }

    /// Returns the width of the halo in game pixels and its opacity, or nothing when it is off.
    pub const fn halo(self) -> Option<(f32, f32)> {
        match self {
            Self::Off => None,
            Self::Subtle => Some((1.25, 0.55)),
            Self::Strong => Some((2.25, 0.9)),
        }
    }

    /// Returns the step `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|step| *step == self).unwrap_or(1) as i32;
        Self::ALL[(at + dir).clamp(0, 2) as usize]
    }
}
