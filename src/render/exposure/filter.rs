//! A neutral density filter in front of the eye: it takes the same share of the light of everything
//! in view, so the camera sees the disc of a star, a billion candela a square metre, without
//! saturating, and every other thing goes black. The game has no filter of its own yet; a
//! development build sets one from the chat to look at the surface of a star.

use bevy::prelude::*;

/// The filter in front of the game camera, by its optical density: 0 is no filter, 5 lets through
/// one part in 100,000, as a solar filter for the eye does.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Filter {
    /// Optical density: the filter lets through `10^-density` of the light. Unit: decades.
    pub density: f32,
}

impl Filter {
    /// Returns the stops of exposure the filter takes away: `density * log2(10)`.
    pub fn stops(&self) -> f32 {
        self.density.max(0.0) * std::f32::consts::LOG2_10
    }
}
