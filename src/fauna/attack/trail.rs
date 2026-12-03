//! The way the striking parts of an attack came between two frames. A tail swung through a full turn
//! or the jaws of a leap move farther in one frame than a robot is wide, so a blow is tested along
//! the path each striking rod swept, as the blades of the robot are (see [`crate::combat::sweep`]),
//! not only where the rod is drawn now: a fast blow does not pass through the robot.

use bevy::math::Vec3;

use crate::combat::sweep;

use super::fight::moves::tune::TRAIL;
use super::touch::Rod;
use super::tune::CONTACT;

/// A rod of no length at the origin: an empty slot of a trail.
const NONE: Rod = Rod {
    from: Vec3::ZERO,
    to: Vec3::ZERO,
    radius: 0.0,
};

/// The rods of the striking parts of an attack as they were drawn last frame, in the order of the
/// parts, at most [`TRAIL`] of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trail {
    /// The rods, the first `kept` of them in use.
    rods: [Rod; TRAIL],
    /// How many rods it holds.
    kept: u8,
}

impl Default for Trail {
    fn default() -> Self {
        Self {
            rods: [NONE; TRAIL],
            kept: 0,
        }
    }
}

/// Returns true when the rod that moved from `was` to `now` came within [`CONTACT`] of the skin of any
/// of the hurtboxes `target` on its way.
pub fn swept(was: &Rod, now: &Rod, target: &[Rod]) -> bool {
    let (from, to) = ([was.from, was.to], [now.from, now.to]);
    target
        .iter()
        .any(|hurt| sweep(from, to, hurt, now.radius + CONTACT).is_some())
}

impl Trail {
    /// Returns how many rods it holds.
    pub fn count(&self) -> usize {
        usize::from(self.kept)
    }

    /// Returns the rod of slot `index` last frame, if it held one.
    pub fn get(&self, index: usize) -> Option<&Rod> {
        self.rods[..usize::from(self.kept)].get(index)
    }

    /// Adds `rod` after the others, while there is room.
    pub fn push(&mut self, rod: Rod) {
        if let Some(slot) = self.rods.get_mut(usize::from(self.kept)) {
            *slot = rod;
            self.kept += 1;
        }
    }
}
