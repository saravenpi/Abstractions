//! How a reaction takes the place of another under way: it starts from the offsets the body shows
//! and fades them out as it builds, instead of snapping back to the pose under them. This is a dead
//! blend, after https://theorangeduck.com/page/dead-blending: the old reaction is frozen where it
//! stood and eased out over [`BLEND`] seconds while the new one is evaluated alone.

use bevy::math::Vec2;

use super::super::pose::Pose;
use super::limbs::offsets;
use super::shape::{React, Reaction};
use super::tune::BLEND;

impl React {
    /// Returns the offsets this reaction lays over the pose now: its own at its depth, and what is
    /// left of the offsets it took over.
    pub fn offset(&self, fallen: bool) -> Pose {
        let k = (self.age / BLEND).clamp(0.0, 1.0);
        let left = 1.0 - k * k * (3.0 - 2.0 * k);
        Pose::default()
            .plus(&offsets(self.kind, self.push, fallen), self.depth())
            .plus(&self.from, left)
    }

    /// Returns a reaction of `kind` pushed along `push` that takes the place of this one on a body
    /// `fallen` or not, from the offsets the body shows now.
    pub fn then(&self, kind: Reaction, push: Vec2, fallen: bool) -> React {
        React {
            from: self.offset(fallen),
            ..React::new(kind, push)
        }
    }
}
