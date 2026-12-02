//! The level of thought of an animal by its distance from the nearest robot: near it thinks ten times a
//! second, probes three points along each way and casts its whiskers; far it thinks twice a second on
//! one probe a way. The way it chose is kept between two thoughts and turned into at the same rate at
//! every level, so nothing jumps when an animal changes level.

use super::tune::{MID, THINK_FAR, THINK_MID, THINK_NEAR, WHISK_MID, WHISK_NEAR};
use crate::fauna::tune::NEAR;

/// How much thought an animal is worth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tier {
    /// Seconds between two thoughts.
    pub every: f32,
    /// Probes of the ground along each way.
    pub rings: u8,
    /// Seconds between two casts of its whiskers, infinite when they are not cast.
    pub whisk: f32,
}

impl Tier {
    /// Returns the tier of an animal `length` metres long, `metres` from the nearest robot.
    pub fn at(metres: f32, length: f32) -> Self {
        let (every, rings, whisk) = match metres - length {
            m if m < NEAR => (THINK_NEAR, 3, WHISK_NEAR),
            m if m < MID => (THINK_MID, 2, WHISK_MID),
            _ => (THINK_FAR, 1, f32::INFINITY),
        };
        Self {
            every,
            rings,
            whisk,
        }
    }

    /// Returns the most heights of the ground an animal of this tier reads in a second: one under it
    /// and its probes along each of the `slots` ways, at every thought.
    pub fn budget(&self, slots: usize) -> f32 {
        (1.0 + slots as f32 * f32::from(self.rings)) / self.every
    }
}
