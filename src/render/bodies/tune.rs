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

/// Share of the luminance of the disc centre that the glow gives at the rim of the disc. The glow
/// falls as the inverse square of the distance from the centre, so the light the star puts out per
/// area sets its brightness, and the disc sets the luminance. Set so that the rim of the corona
/// of the Sun matches the far halo of the Sun at twice the angle where the disc appears, within
/// about 1.5 times (see `corona_shape`). Unit: a share, from 0 to 1.
pub const CORONA_SHARE: f32 = 1.0e-5;

/// Least radius of the glow past the rim of its disc, in radii of the disc, so the quad of a dim
/// star is never empty. Unit: star radii.
pub const CORONA_LEAST: f32 = 2.0;

/// Most radius of the glow past the rim of its disc, in radii of the disc, however bright the disc
/// is: a giant glows no further than this in radii, though it is wider in metres. Unit: star radii.
pub const CORONA_MOST: f32 = 32.0;

/// Least luminance of the glow the eye takes for light, as a share of the white of the reference
/// exposure: one step of an 8-bit display, 1 in 255. The glow reaches out to where it falls to this.
/// Unit: a share of white.
pub const CORONA_FLOOR: f32 = 1.0 / 255.0;

/// Multiple of the angular radius at which the disc appears (`STAR_POINT`) at which the corona is
/// whole: it rises from nothing where the disc appears. Unit: multiples of `STAR_POINT`.
pub const CORONA_RISE: f32 = 2.0;

/// Apparent radius of the glow, its reach in radii times the angular radius of the disc, at which
/// the corona starts to fade as the camera nears the star. Unit: radians.
pub const CORONA_NEAR: f32 = 0.1;

/// Apparent radius of the glow at which the corona is gone: the edge of a 75 degree view, about
/// 0.65 radians, rounded down to keep the glow off the screen edge. Unit: radians.
pub const CORONA_FAR: f32 = 0.6;
