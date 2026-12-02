//! Shelter: how much of the open sky reaches the camera. The ambient light of the sky fades as the camera
//! goes down a cave or a hole, so the lights and the glowing life there read. The world measures how deep
//! under the ground the camera stands and writes it here; the palette scales the ambient light by it.

use bevy::prelude::*;

/// Metres under the ground at which the light of the sky starts to fade, and by which it is gone.
const DEPTH: (f32, f32) = (1.5, 10.0);

/// Share of the ambient light of the open sky left deep under the ground: a little light the rock passes
/// on from the mouth.
const DARK: f32 = 0.04;

/// Seconds the eye takes to settle to a new light, as a time constant: about 1.5 s to adapt.
const SETTLE: f32 = 0.5;

/// Share of the ambient light of the open sky that reaches the camera, from [`DARK`] deep under the ground
/// to 1 in the open.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Shelter(pub f32);

impl Default for Shelter {
    /// The open sky.
    fn default() -> Self {
        Self(1.0)
    }
}

impl Shelter {
    /// Returns the share of the ambient light of the open sky that reaches a camera `depth` metres under the
    /// ground: all of it above the ground and just under it, [`DARK`] from 10 m down, eased between.
    pub fn of(depth: f32) -> f32 {
        let t = ((depth - DEPTH.0) / (DEPTH.1 - DEPTH.0)).clamp(0.0, 1.0);
        1.0 - (1.0 - DARK) * t * t * (3.0 - 2.0 * t)
    }

    /// Eases the shelter towards the share of the sky a camera `depth` metres under the ground gets, over
    /// `dt` seconds, as an eye adapts.
    pub fn ease(&mut self, depth: f32, dt: f32) {
        let k = 1.0 - (-dt.max(0.0) / SETTLE).exp();
        self.0 += (Self::of(depth) - self.0) * k;
    }
}
