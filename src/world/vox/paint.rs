//! The colours of dug ground: the top takes, cell by cell, the colour the land has there, with the crater
//! tint a chunk gives each triangle, and the ground under it is soil, then the stone of the planet.

use std::sync::Arc;

use bevy::prelude::*;

use super::brick::matter;
use super::key::{RegionKey, dir};
use crate::world::colormap;
use crate::world::digs::tinted;
use crate::world::mesh::leaf_coord;
use crate::world::shapes::srgb;
use crate::world::{CHUNK_SIZE, Globe, Reading, Surface, Terrain};

/// sRGB colour of the soil under the surface: the colour dug craters are tinted toward.
const SOIL_RGB: (f32, f32, f32) = (0.24, 0.19, 0.14);

/// 2 m cells along each side of a region.
const CELLS: usize = 32;

/// The colour lookups of the ground of a region.
#[derive(Debug, Clone, PartialEq)]
pub struct Paint {
    /// The colours of the two triangles of each 2 m cell, cell `(i, j)` at `i * 32 + j`.
    tops: Vec<[[f32; 2]; 2]>,
    /// The colour of soil.
    soil: [f32; 2],
    /// The colour of the stone of the planet.
    stone: [f32; 2],
    /// The linear colours of soil and of stone, which a vein is mixed into.
    bare: [[f32; 4]; 2],
}

/// Returns the colour lookup of sRGB colour `rgb`.
fn lookup(rgb: (f32, f32, f32)) -> [f32; 2] {
    colormap::uv(srgb(rgb.0, rgb.1, rgb.2))
}

/// Returns the view the leaf chunk of region `key` of `globe` is built in, and its coordinate there.
pub(super) fn leaf(globe: &Arc<Globe>, key: RegionKey) -> (Terrain, IVec2) {
    let id = key.id(globe.leaf_level());
    let face = Terrain::on(globe.clone(), globe.face_chart(id.face));
    let view = face.home(leaf_coord(&face, id), CHUNK_SIZE).view;
    let coord = leaf_coord(&view, id);
    (view, coord)
}

/// Returns how deep the craters dug the deepest corner of triangle `half` of 2 m cell `(i, j)`, from
/// `crater`, the crater depth at each 2 m vertex: what a chunk tints that triangle by.
fn peak(crater: &dyn Fn(usize, usize) -> f32, (i, j, half): (usize, usize, usize)) -> f32 {
    let corners = [
        [(i, j), (i, j + 1), (i + 1, j)],
        [(i + 1, j), (i, j + 1), (i + 1, j + 1)],
    ];
    corners[half]
        .iter()
        .map(|(a, b)| crater(*a, *b))
        .fold(0.0, f32::max)
}

/// Returns the colour of the land over 2 m cell `(i, j)` of region `key` of `globe`, whose heights `land`
/// gives at metres from the low corner of the region: the colour of the ground at the reading of the
/// cell, in its own biome and with no dither.
fn top(
    globe: &Globe,
    key: RegionKey,
    land: &dyn Fn(f32, f32) -> f32,
    (i, j): (usize, usize),
) -> [f32; 2] {
    let (x, z) = (i as f32 * 2.0 + 1.0, j as f32 * 2.0 + 1.0);
    let way = dir(
        key,
        globe.leaf_level(),
        (i * 4 + 2) as f64,
        (j * 4 + 2) as f64,
    );
    let rise = Vec2::new(
        land(x + 1.0, z) - land(x - 1.0, z),
        land(x, z + 1.0) - land(x, z - 1.0),
    );
    let reading = Reading {
        height: land(x, z),
        slope: rise.length() * 0.5,
    };
    let (biome, locale) = (globe.biome(way), globe.locale(way));
    let bed = globe.mark(way, 0.0);
    let (rgb, _) = globe
        .lands()
        .colour(reading, [biome; 2], Some(&locale), bed);
    lookup(rgb)
}

/// Paints region `key` of `globe` from the heights its leaf chunk draws, `land`, at metres from its low
/// corner, and the crater depth at each 2 m vertex, `crater`. Each 2 m cell takes one colour for its
/// two triangles, each tinted by the craters as a chunk tints it.
///
/// The colours are not read through the chunk mesher: its per-triangle colours fell one step of the
/// colour lookup away from what the chunks draw on open ground, which showed as scattered triangles.
pub fn paint(
    globe: &Arc<Globe>,
    key: RegionKey,
    (land, crater): (&dyn Fn(f32, f32) -> f32, &dyn Fn(usize, usize) -> f32),
) -> Paint {
    let cells = (0..CELLS).flat_map(|i| (0..CELLS).map(move |j| (i, j)));
    let tinted_pair = |(i, j): (usize, usize)| {
        let colour = top(globe, key, land, (i, j));
        [0, 1].map(|half| tinted(colour, peak(crater, (i, j, half))))
    };
    let tops = cells.map(tinted_pair).collect();
    let way = dir(key, globe.leaf_level(), 64.0, 64.0);
    let rock = globe
        .lands()
        .rgb(Surface::Rock, globe.biome(way), land(32.0, 32.0));
    Paint {
        tops,
        soil: lookup(SOIL_RGB),
        stone: lookup(rock),
        bare: [SOIL_RGB, rock].map(|(r, g, b)| srgb(r, g, b)),
    }
}

impl Paint {
    /// Returns the colour lookup of material `stuff` at `(x, z)` in 2 m cells from the low corner: for
    /// the top, the colour of the 2 m triangle under that point.
    pub fn of(&self, stuff: u8, x: f32, z: f32) -> [f32; 2] {
        match stuff {
            matter::TOP => {
                let last = (CELLS - 1) as f32;
                let (i, j) = (x.floor().clamp(0.0, last), z.floor().clamp(0.0, last));
                let half = usize::from((x - i) + (z - j) > 1.0);
                self.tops[i as usize * CELLS + j as usize][half]
            }
            matter::SOIL => self.soil,
            _ => self.stone,
        }
    }

    /// Returns the colour lookup of dug ground of material `stuff` where a vein runs through it:
    /// `share` of the linear colour `tone` of its mineral mixed into the soil or the stone.
    pub fn veined(&self, stuff: u8, tone: [f32; 3], share: f32) -> [f32; 2] {
        let from = self.bare[usize::from(stuff != matter::SOIL)];
        let mixed = |i: usize| from[i] + (tone[i] - from[i]) * share;
        colormap::uv([mixed(0), mixed(1), mixed(2), 1.0])
    }
}
