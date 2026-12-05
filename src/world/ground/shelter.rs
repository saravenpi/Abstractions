//! The share of the sky a place of the ground sees, from the real shape of the ground around it: the
//! `ATTRIBUTE_SHELTER` a terrain mesh carries, which `ground/shelter.wesl` lights a pit by.
//!
//! Level ground whose horizon stands `a` above the level sees `cos²(a)` of the light of a uniform sky, the
//! view factor of a cosine-weighted hemisphere cut at that height. A pit is read along the line through its
//! centre: the rim on the near side and on the far side, each as high above the floor as the floor is dug.

use std::f32::consts::PI;

/// Least run to a rim the share is worked out over, so a point on the rim itself reads open. Unit: metres.
const LEAST_RUN: f32 = 0.01;

/// Returns the share of the sky level ground sees, from 0 to 1, when it lies `depth` metres under a rim
/// `near` metres away on one side and `far` metres away on the other: the mean of the two horizons.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the dig tint calls it once it writes the shelter of a dug mesh"
    )
)]
pub fn open_sky(depth: f32, near: f32, far: f32) -> f32 {
    let seen = |run: f32| {
        let rise = depth.max(0.0) / run.max(LEAST_RUN);
        1.0 / (1.0 + rise * rise)
    };
    0.5 * (seen(near) + seen(far))
}

/// Returns the share of the sky ground `distance` metres from the centre of a crater of `radius` metres
/// sees, the crater dug `depth` metres at its centre in the cosine bowl of `digs::map`: 1 outside it.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the dig tint calls it once it writes the shelter of a dug mesh"
    )
)]
pub fn crater_sky(distance: f32, radius: f32, depth: f32) -> f32 {
    if radius <= LEAST_RUN || distance >= radius {
        return 1.0;
    }
    let dug = depth.max(0.0) * 0.5 * (1.0 + (PI * distance / radius).cos());
    open_sky(dug, radius - distance, radius + distance)
}
