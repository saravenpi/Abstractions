//! What the tests of the paint by region share: the value of a colour and a spot on a part at rest.

use bevy::math::Vec3;

use crate::life::Species;
use crate::life::body::fine::zone::Spot;
use crate::life::body::frame;

/// Least step in value between two regions meant to read apart, as a share of the darker one.
pub const STEP: f32 = 0.1;

/// Returns the perceived value of a linear RGB colour, 0 for black to 1 for white.
pub fn value(colour: [f32; 3]) -> f32 {
    (0.2126 * colour[0] + 0.7152 * colour[1] + 0.0722 * colour[2]).powf(1.0 / 2.2)
}

/// Returns the spot of part `index` of `species` at its place at rest moved by `off`, facing
/// `normal`, `along` its length.
pub fn spot(species: &Species, index: usize, (off, normal): (Vec3, Vec3), along: f32) -> Spot {
    Spot {
        at: frame(&species.body.parts, index).0 + off,
        normal: normal.normalize(),
        part: index as u8,
        along,
    }
}
