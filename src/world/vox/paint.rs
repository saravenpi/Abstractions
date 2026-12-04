//! The colours of dug ground: the top takes, triangle by triangle, the colour the finest chunk mesh gives
//! the 2 m triangle it lies on, its crater tint included, and the ground under it is soil, then the stone
//! of the planet.

use std::sync::Arc;

use bevy::prelude::*;

use super::brick::matter;
use super::key::{RegionKey, dir};
use crate::world::colormap;
use crate::world::digs::tinted;
use crate::world::mesh::{chunk_colours, leaf_coord};
use crate::world::shapes::srgb;
use crate::world::{CHUNK_SIZE, Globe, Surface, Terrain};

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

/// Paints region `key` of `globe` from the heights its leaf chunk draws, `dug`, row `i` along x, the
/// crater depth at each 2 m vertex, `crater`, and the height of its middle, `middle`.
pub fn paint(
    globe: &Arc<Globe>,
    key: RegionKey,
    (dug, crater): (&[Vec<f32>], &dyn Fn(usize, usize) -> f32),
    middle: f32,
) -> Paint {
    let (view, coord) = leaf(globe, key);
    let colours = chunk_colours(&view, coord, dug);
    let top = |(k, pair): (usize, &[[f32; 4]; 2])| {
        let (i, j) = (k / CELLS, k % CELLS);
        [0, 1].map(|half| tinted(colormap::uv(pair[half]), peak(crater, (i, j, half))))
    };
    let tops = colours.iter().enumerate().map(top).collect();
    let way = dir(key, globe.leaf_level(), 64.0, 64.0);
    let rock = globe.lands().rgb(Surface::Rock, globe.biome(way), middle);
    Paint {
        tops,
        soil: lookup(SOIL_RGB),
        stone: lookup(rock),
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
}
