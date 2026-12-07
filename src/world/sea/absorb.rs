//! The colour of water over a bed, by depth: Beer-Lambert absorption per channel and the light the water
//! scatters back. `offing.wesl` draws it on the GPU, for the near sea and for the sea the terrain paints
//! from afar, and the ball of the planet bakes it here, so the sea is one colour model from the beach to
//! orbit.

use bevy::math::Vec3;

use super::liquid::Liquid;
use super::tune::{EXTINCTION, IOR, SCATTER_RATE};

/// Returns the metres light travels through water `depth` metres deep, seen at the cosine `ndv` from the
/// vertical: down to the bed from the sky, and back up to the eye along the refracted view.
pub fn path(depth: f32, ndv: f32) -> f32 {
    let bent = (1.0 - ndv * ndv) / (IOR * IOR);
    let down = (1.0 - bent).max(0.0).sqrt().max(0.5);
    depth.max(0.0) * (1.0 + 1.0 / down)
}

/// Returns the share of the light of the bed that crosses `path` metres of `liquid`, per channel: none
/// through a liquid that covers its bed.
pub fn through(liquid: &Liquid, path: f32) -> Vec3 {
    (-EXTINCTION * path).exp() * (1.0 - liquid.cover)
}

/// Returns the colour `liquid` scatters back along `path` metres: its shallow tint on a thin layer, its deep
/// colour on a thick one.
pub fn scatter(liquid: &Liquid, path: f32) -> Vec3 {
    liquid
        .shallow
        .lerp(liquid.deep, 1.0 - (-SCATTER_RATE * path).exp())
}

/// Returns the colour of a bed of colour `bed` seen straight down through `depth` metres of `liquid`, in
/// full light: the colour the ball of the planet bakes for ground under the sea.
pub fn under(bed: Vec3, depth: f32, liquid: &Liquid) -> Vec3 {
    let path = path(depth, 1.0);
    let through = through(liquid, path);
    bed * through + scatter(liquid, path) * (Vec3::ONE - through)
}

#[cfg(test)]
#[path = "tests_absorb.rs"]
mod tests;
