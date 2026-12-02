//! The crosshair options: how large the crosshair is drawn and in which colour, so that a player
//! who sees it badly can make it larger or give it a colour that stands out. The defaults are
//! the look the game had before the options existed.

use serde::{Deserialize, Serialize};

/// The colour of the crosshair. The colours themselves are in `ui::crosshair`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CrosshairColour {
    /// White with the dot at 80 percent: the look before the option existed.
    #[default]
    Soft,
    /// Opaque white.
    White,
    /// Opaque white with a black edge, which reads over a bright and over a dark ground.
    Edged,
    /// Yellow.
    Yellow,
    /// Cyan.
    Cyan,
    /// Magenta.
    Magenta,
    /// Green.
    Green,
}

impl CrosshairColour {
    /// Every colour, the default first.
    pub const ALL: [CrosshairColour; 7] = [
        Self::Soft,
        Self::White,
        Self::Edged,
        Self::Yellow,
        Self::Cyan,
        Self::Magenta,
        Self::Green,
    ];

    /// Returns the name of the colour, as the settings show it.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Soft => "Soft white",
            Self::White => "White",
            Self::Edged => "Edged white",
            Self::Yellow => "Yellow",
            Self::Cyan => "Cyan",
            Self::Magenta => "Magenta",
            Self::Green => "Green",
        }
    }

    /// Returns the colour `dir` places from this one, staying on the first and the last.
    pub fn moved(self, dir: i32) -> Self {
        let at = Self::ALL.iter().position(|c| *c == self).unwrap_or(0) as i32;
        Self::ALL[(at + dir).clamp(0, Self::ALL.len() as i32 - 1) as usize]
    }
}

/// The crosshair options.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(default)]
pub struct Crosshair {
    /// Size of the crosshair in percent of the size it had before the option existed: one of
    /// [`Crosshair::SIZES`]. Any other number in a file moves to the nearest step when read.
    #[serde(deserialize_with = "nearest_size")]
    pub size: u32,
    /// Its colour.
    pub colour: CrosshairColour,
}

impl Default for Crosshair {
    fn default() -> Self {
        Self {
            size: Self::SIZES[0],
            colour: CrosshairColour::Soft,
        }
    }
}

impl Crosshair {
    /// Every size, in percent, from the default. Each keeps every width and length of the
    /// crosshair on whole pixels: its measures at 100 percent are even.
    pub const SIZES: [u32; 5] = [100, 150, 200, 250, 300];

    /// Returns the factor the size multiplies every measure of the crosshair by.
    pub fn scale(self) -> f32 {
        self.size as f32 / 100.0
    }

    /// Returns the size `dir` steps from this one, staying on the first and the last.
    pub fn resized(self, dir: i32) -> u32 {
        let last = Self::SIZES.len() as i32 - 1;
        Self::SIZES[(step_of(self.size) as i32 + dir).clamp(0, last) as usize]
    }

    /// Returns the size with its unit, as the settings show it.
    pub fn size_label(self) -> String {
        format!("{}%", self.size)
    }
}

/// Returns the index in [`Crosshair::SIZES`] of the step nearest to `percent`; a number halfway
/// between two steps takes the smaller one.
fn step_of(percent: u32) -> usize {
    (0..Crosshair::SIZES.len())
        .min_by_key(|&i| Crosshair::SIZES[i].abs_diff(percent))
        .unwrap_or(0)
}

/// Reads a size and moves it to the nearest step, so that a file edited by hand still loads.
fn nearest_size<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<u32, D::Error> {
    let percent = u32::deserialize(reader)?;
    Ok(Crosshair::SIZES[step_of(percent)])
}
