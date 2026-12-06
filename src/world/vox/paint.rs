//! The colours of dug ground: the top takes, cell by cell, the colour the land has there, with the crater
//! tint and the bared vein a chunk gives each triangle, and the ground under it is soil, then the stone
//! of the planet in the warm grey of bared rock.

use std::sync::Arc;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::brick::matter;
use super::key::{RegionKey, dir, point};
use super::tune::CELL;
use crate::world::colormap;
use crate::world::digs::{bedrock, crater, veined};
use crate::world::mesh::leaf_coord;
use crate::world::rocks::Vein;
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
    /// The shares of ground material of the land over each 2 m cell, as the terrain lays them, see
    /// `Lands::shares`.
    strata: Vec<[f32; 4]>,
    /// The colour of soil.
    soil: [f32; 2],
    /// The colour of the stone of the planet as a dig lays it bare: the warm grey of [`bedrock`].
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

/// Returns the colour and the shares of ground material of the land over 2 m cell `(i, j)` of region
/// `key` of `globe`, whose heights `land` gives at metres from the low corner of the region: those of the
/// ground at the reading of the cell, in its own biome and with no dither.
fn top(
    globe: &Globe,
    key: RegionKey,
    land: &dyn Fn(f32, f32) -> f32,
    (i, j): (usize, usize),
) -> ([f32; 2], [f32; 4]) {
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
    let shares = globe
        .lands()
        .shares(reading, [biome; 2], (Some(&locale), bed));
    (lookup(rgb), shares)
}

/// Returns the planet position of the middle of triangle `half` of 2 m cell `(i, j)` of region `key` of
/// `globe`, on the dug ground `land` gives at metres from the low corner of the region: where a chunk
/// reads the vein a crater lays bare on that triangle.
fn bared(
    globe: &Globe,
    key: RegionKey,
    land: &dyn Fn(f32, f32) -> f32,
    (i, j, half): (usize, usize, usize),
) -> DVec3 {
    let third = (1 + half) as f32 / 3.0;
    let (x, z) = ((i as f32 + third) * 2.0, (j as f32 + third) * 2.0);
    let cells = Vec3::new(x, land(x, z), z) / CELL;
    point(key, (globe.leaf_level(), globe.radius()), cells)
}

/// The heights a leaf chunk draws, at metres from its low corner, and the crater depth at each 2 m
/// vertex, as a region is painted from them.
type Ground<'a> = (&'a dyn Fn(f32, f32) -> f32, &'a dyn Fn(usize, usize) -> f32);

/// Paints region `key` of `globe` from the heights its leaf chunk draws, `land`, at metres from its low
/// corner, and the crater depth at each 2 m vertex, `dug`. Each 2 m cell takes one colour for its two
/// triangles, each tinted by the craters and by the vein they lay bare as a chunk tints it.
///
/// The colours are not read through the chunk mesher: its per-triangle colours fell one step of the
/// colour lookup away from what the chunks draw on open ground, which showed as scattered triangles.
pub fn paint(globe: &Arc<Globe>, key: RegionKey, (land, dug): Ground) -> Paint {
    let cells = (0..CELLS).flat_map(|i| (0..CELLS).map(move |j| (i, j)));
    let vein = Vein::new(globe.record(), globe.seed());
    let tinted_pair = |(i, j): (usize, usize)| {
        let (colour, shares) = top(globe, key, land, (i, j));
        let pair = [0, 1].map(|half| {
            let middle = || bared(globe, key, land, (i, j, half));
            crater(colour, peak(dug, (i, j, half)), &vein, middle)
        });
        (pair, shares)
    };
    let (tops, strata) = cells.map(tinted_pair).unzip();
    let way = dir(key, globe.leaf_level(), 64.0, 64.0);
    let rock = bedrock(
        globe
            .lands()
            .rgb(Surface::Rock, globe.biome(way), land(32.0, 32.0)),
    );
    Paint {
        tops,
        strata,
        soil: lookup(SOIL_RGB),
        stone: lookup(rock),
        bare: [SOIL_RGB, rock].map(|(r, g, b)| srgb(r, g, b)),
    }
}

impl Paint {
    /// Returns the colour lookup and the shares of ground material of material `stuff` at `(x, z)` in 2 m
    /// cells from the low corner: for the top, the colour of the 2 m triangle under that point and the
    /// shares of the land over its cell; for soil its colour and open ground; for stone its colour and all
    /// rock.
    pub fn of(&self, stuff: u8, x: f32, z: f32) -> ([f32; 2], [f32; 4]) {
        match stuff {
            matter::TOP => {
                let last = (CELLS - 1) as f32;
                let (i, j) = (x.floor().clamp(0.0, last), z.floor().clamp(0.0, last));
                let half = usize::from((x - i) + (z - j) > 1.0);
                let cell = i as usize * CELLS + j as usize;
                (self.tops[cell][half], self.strata[cell])
            }
            matter::SOIL => (self.soil, [0.0; 4]),
            _ => (self.stone, [1.0, 0.0, 0.0, 0.0]),
        }
    }

    /// Returns the colour lookup of dug ground of material `stuff` where a vein runs through it:
    /// `share` of the linear colour `tone` of its mineral mixed into the soil or the stone.
    pub fn veined(&self, stuff: u8, tone: [f32; 3], share: f32) -> [f32; 2] {
        let [r, g, b, _] = self.bare[usize::from(stuff != matter::SOIL)];
        veined([r, g, b], tone, share)
    }
}
