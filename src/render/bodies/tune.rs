//! Tuning of the hand-over between the ground of the world and the ball of the sky.

/// Seconds the veil takes to fade from whole to nothing when the ground of the world comes in under
/// it at once, as it does on the way down: half a second, as Cesium fades its tiles. Seconds.
pub const VEIL_SECONDS: f32 = 0.5;

/// Distance from the centre of the planet under the camera, in its radii, up to which its ball is
/// drawn as the veil over the world, and past which as an opaque body: well past the hand-over,
/// where the veil is whole and the two draws are the same picture. Planet radii.
pub const VEIL_REACH: f64 = 1.65;

/// How much higher than the highest ground the bake read the veil stands, as a share of that
/// height: the ground the world draws between the corners of the bake rises a little higher. A
/// share of 1.
pub const PEAK_SHARE: f32 = 1.1;

/// Metres the veil stands above that again, for the trees and the rocks on the highest ground.
/// Metres.
pub const PEAK_SPARE: f32 = 100.0;
