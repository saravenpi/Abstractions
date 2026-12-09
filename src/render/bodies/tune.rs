//! Tuning of the hand-over between the ground of the world and the ball of the sky.

/// Seconds the veil takes to fade from whole to nothing when the ground of the world comes in under
/// it at once, as it does on the way down: half a second, as Cesium fades its tiles. Seconds.
pub const VEIL_SECONDS: f32 = 0.5;

/// Distance from the centre of the planet under the camera, in its radii, up to which its ball is
/// drawn as the veil over the world, and past which as an opaque body: well past the hand-over,
/// where the veil is whole and the two draws are the same picture. Planet radii.
pub const VEIL_REACH: f64 = 2.0;

/// How much higher than the highest ground the bake read the veil stands, as a share of that
/// height: the ground the world draws between the corners of the bake rises a little higher. A
/// share of 1.
pub const PEAK_SHARE: f32 = 1.1;

/// Metres the veil stands above that again, for the trees and the rocks on the highest ground.
/// Metres.
pub const PEAK_SPARE: f32 = 100.0;

/// Most bodies whose shadows one body takes at a time: the nearest ones that stand between it and
/// its star. A body with more in the way takes the nearest of them and no more. A count.
pub const OCCLUDERS: usize = 4;

/// Angular radius from which the disc of the star is drawn as its true ball, darkened toward its rim,
/// grained by its cells, marked by its spots and turning: about 8 pixels of the game view. Under it the
/// disc is a few pixels of saturated light and keeps one material that does not change. Radians.
pub const STAR_DETAIL: f32 = 0.02;

/// Radius of the glow of a star's light past the rim of its disc, in radii of the disc. The glow is
/// drawn out to this distance and no further, where it has fallen to a few millionths of the disc.
/// Unit: star radii.
pub const CORONA_REACH: f32 = 12.0;

/// Share of the luminance of the disc centre that the glow gives at the rim of the disc. The glow
/// falls as the inverse square of the distance from the centre, so the light the star puts out per
/// area sets its brightness, and the disc sets the luminance. A tuning value, not a measurement.
/// Unit: a share, from 0 to 1.
pub const CORONA_SHARE: f32 = 1.0e-4;
