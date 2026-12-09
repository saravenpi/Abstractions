//! The shape of the corona: how far its glow reaches past the disc, set by the luminance of the
//! disc, and how strong it shows, faded in where the disc appears and faded out as the glow would
//! fill the view. The glow itself is `corona.wesl`.

use bevy::camera::Exposure;

use crate::render::bodies::STAR_POINT;
use crate::render::bodies::tune::{
    CORONA_FAR, CORONA_FLOOR, CORONA_LEAST, CORONA_MOST, CORONA_NEAR, CORONA_RISE, CORONA_SHARE,
};
use crate::render::smoothstep;

/// Returns the luminance in cd/m2 of the game scale that the reference exposure shows as white:
/// the inverse of the exposure Bevy takes from [`Exposure::EV100_BLENDER`], `1.2 * 2^EV100`. Unit:
/// cd/m2.
fn white() -> f32 {
    1.2 * Exposure::EV100_BLENDER.exp2()
}

/// Returns the reach of the glow in radii of its disc, for a disc of mean luminance `nits` in the
/// game scale. The glow is `CORONA_SHARE * nits / rho^2` in linear light, times the exposure, and
/// it falls to the least step the eye takes, `CORONA_FLOOR` of white, at
/// `rho = sqrt(CORONA_SHARE * nits / (CORONA_FLOOR * white))`. The reach is kept between
/// `CORONA_LEAST` and `CORONA_MOST` radii. Unit: star radii.
pub fn reach(nits: f32) -> f32 {
    (CORONA_SHARE * nits / (CORONA_FLOOR * white()))
        .sqrt()
        .clamp(CORONA_LEAST, CORONA_MOST)
}

/// Returns the strength of the corona, a share from 0 to 1 that scales its glow. It rises from 0
/// at the angular radius `disc` where the disc appears (`STAR_POINT`) to 1 at `CORONA_RISE` times
/// that. It falls from 1 to 0 as the apparent radius of the glow, its reach `radii` times `disc`,
/// grows from `CORONA_NEAR` to `CORONA_FAR` radians, so a close approach is not a white veil.
/// Unit: share, from 0 to 1.
pub fn strength(disc: f32, radii: f32) -> f32 {
    let rise = smoothstep(STAR_POINT, CORONA_RISE * STAR_POINT, disc);
    let apparent = radii * disc;
    rise * (1.0 - smoothstep(CORONA_NEAR, CORONA_FAR, apparent))
}
