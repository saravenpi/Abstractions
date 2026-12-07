//! The deck of a gas giant: a smooth sphere at the sea level radius, coloured in soft latitude bands.
//!
//! Nothing here samples the ground. The bands follow the latitude, and a little seeded noise bends them
//! in the colour only, so a deck of any size costs the same per vertex.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::frame::Frame;
use super::patch::Patch;
use super::skirt;
use super::smooth::{SmoothMesh, TERRAIN, Vertex};
use super::span::Span;
use crate::world::Globe;
use crate::world::islands::gradient;

/// Cells along one side of every deck node: 230 m cells on the deepest nodes of a 150 km giant, which
/// leaves the cells a few centimetres under the sphere.
pub const CELLS: usize = 16;

/// Bands from pole to pole, light and dark together counting as two.
const BANDS: f64 = 9.0;

/// How far the seeded noise moves a band, in radians of its wave.
const WOBBLE: f64 = 0.9;

/// Waves of the noise around the planet: a few large swirls, never the grain of ground.
const SWIRL: f64 = 2.5;

/// Returns the linear RGBA colour of the deck of `globe` in unit direction `dir`: the sea and land tones
/// of its look, blended by a wave of the latitude that the seeded noise bends.
pub fn band(globe: &Globe, dir: DVec3) -> [f32; 4] {
    let look = globe.record().class.look();
    let latitude = dir.y.clamp(-1.0, 1.0).asin();
    let seed = (globe.seed() ^ globe.seed() >> 32) as u32;
    let swirl = gradient(seed, (dir * SWIRL).to_array())
        + 0.45 * gradient(seed.wrapping_add(17), (dir * (2.6 * SWIRL)).to_array());
    let wave = (latitude * BANDS + swirl * WOBBLE).sin();
    let t = (0.5 + 0.5 * wave) as f32;
    let rgb = look.sea.lerp(look.land, t * t * (3.0 - 2.0 * t));
    [rgb.x, rgb.y, rgb.z, 1.0]
}

/// Adds the deck over `span` to `mesh` in `frame`: one vertex per grid point at height 0, lit as the
/// sphere is and in the band colour of its direction, two triangles per cell, and skirts `skirt` metres
/// deep when that is above 0.
pub fn fill(mesh: &mut SmoothMesh, span: &Span, frame: &Frame, skirt: f32) {
    let n = span.n;
    let flat = vec![vec![0.0; n + 1]; n + 1];
    let patch = Patch::new(span, frame, &flat, f32::NEG_INFINITY);
    let globe = span.terrain.globe();
    let base = mesh.count();
    for (i, j) in (0..=n).flat_map(|i| (0..=n).map(move |j| (i, j))) {
        let [r, g, b, _] = band(globe, span.dir(i, j));
        mesh.push(Vertex {
            at: patch.at(i, j),
            normal: patch.up(i, j),
            colour: [r, g, b, TERRAIN],
            strata: [0.0; 4],
            turf: None,
            toward: None,
        });
    }
    for corners in patch.triangles_kept(|_, _, _| true) {
        mesh.tri(corners.map(|k| base + k));
    }
    if skirt > 0.0 {
        skirt::add(mesh, &patch, base, &|_, _| skirt);
    }
}
