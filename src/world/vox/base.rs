//! The ground a region starts from: solid under the 2 m triangles the finest chunk mesh draws, lowered
//! by the craters the region took in. Lying on those triangles is what makes the seam with the chunk
//! mesh exact.

use std::sync::Arc;

use bevy::prelude::*;

use super::brick::matter;
use super::key::{RegionKey, dir};
use super::paint::{Paint, paint};
use super::tune::{CELL, SOIL, STEPS, TOPSOIL};
use crate::world::Globe;
use crate::world::digs::{DigStamp, crater_depth};
use crate::world::globe::Grain;

/// First 2 m grid vertex the base holds along each axis, one past the low edge of the region.
const FIRST: i32 = -1;

/// Last 2 m grid vertex the base holds along each axis, one past the high edge of the region.
const LAST: i32 = 33;

/// Vertices the base holds along each axis.
const SIDE: i32 = LAST - FIRST + 1;

/// Metres between two grid vertices.
const STEP: f32 = 2.0;

/// The heights of the 2 m grid over a region and one vertex around it, and the colours of its cells.
#[derive(Debug, Clone, PartialEq)]
pub struct Base {
    /// Heights of the ground once the craters of the region are taken out, in metres above sea level.
    dug: Vec<f32>,
    /// The colours ground is drawn in.
    paint: Paint,
}

/// Returns the index of grid vertex `(i, j)` in the lists of a base, held to the vertices it has.
fn at(i: i32, j: i32) -> usize {
    let (i, j) = (i.clamp(FIRST, LAST) - FIRST, j.clamp(FIRST, LAST) - FIRST);
    (i * SIDE + j) as usize
}

/// Returns the height the 2 m triangles over `grid` draw at `(x, z)` metres from the low corner of the
/// region: the three corners of the triangle under it, interpolated, as [`crate::world::Drawn`] does.
fn lerp(grid: &[f32], x: f32, z: f32) -> f32 {
    let cell = Vec2::new(x, z) / STEP;
    let (i, j) = (cell.x.floor(), cell.y.floor());
    let (u, v) = (cell.x - i, cell.y - j);
    let h = |a: i32, b: i32| grid[at(i as i32 + a, j as i32 + b)];
    if u + v <= 1.0 {
        h(0, 0) + u * (h(1, 0) - h(0, 0)) + v * (h(0, 1) - h(0, 0))
    } else {
        h(1, 1) + (1.0 - u) * (h(0, 1) - h(1, 1)) + (1.0 - v) * (h(1, 0) - h(1, 1))
    }
}

/// Returns the material of solid ground `depth` metres under the ground the region starts from: the
/// surface the chunk mesh draws, craters included, so a crater floor keeps the colour the chunk gives it.
fn matter_at(depth: f32) -> u8 {
    if depth < TOPSOIL {
        matter::TOP
    } else if depth < SOIL {
        matter::SOIL
    } else {
        matter::STONE
    }
}

impl Base {
    /// Reads the base of region `key` of `globe` with the craters `craters` taken out.
    pub fn of(globe: &Arc<Globe>, key: RegionKey, craters: &[DigStamp]) -> Self {
        let (level, radius) = (globe.leaf_level(), globe.radius());
        let mut land = Vec::with_capacity((SIDE * SIDE) as usize);
        let mut dug = Vec::with_capacity((SIDE * SIDE) as usize);
        for (i, j) in (FIRST..=LAST).flat_map(|i| (FIRST..=LAST).map(move |j| (i, j))) {
            let way = dir(key, level, f64::from(i * 4), f64::from(j * 4));
            let height = globe.height_seen(way, Grain::Fine);
            land.push(height);
            dug.push(height - crater_depth(craters, way, radius));
        }
        let crater =
            |i: usize, j: usize| land[at(i as i32, j as i32)] - dug[at(i as i32, j as i32)];
        let paint = paint(globe, key, (&|x, z| lerp(&dug, x, z), &crater));
        Self { dug, paint }
    }

    /// Returns the height of the ground the region starts from at `(x, z)` cells, in cells.
    pub fn floor(&self, x: f32, z: f32) -> f32 {
        lerp(&self.dug, x * CELL, z * CELL) / CELL
    }

    /// Returns the distance and the material of lattice point `p` before any op.
    pub fn sample(&self, p: IVec3) -> (i8, u8) {
        let (x, z) = (p.x as f32 * CELL, p.z as f32 * CELL);
        let dug = lerp(&self.dug, x, z);
        let y = p.y as f32 * CELL;
        let steps = ((y - dug) / CELL * STEPS as f32)
            .round()
            .clamp(-127.0, 127.0);
        (steps as i8, matter_at(dug - y))
    }

    /// Returns the colour lookup a triangle of material `stuff` whose middle lies at `(x, z)` cells is
    /// drawn with. Dug ground, soil or stone, that a vein crosses takes `vein`, the linear colour of the
    /// mineral and its share; the top never does: a crater floor shows the vein it lays bare through
    /// the paint of the region.
    pub fn colour(&self, stuff: u8, (x, z): (f32, f32), vein: Option<([f32; 3], f32)>) -> [f32; 2] {
        match vein.filter(|_| stuff != matter::TOP) {
            Some((tone, share)) => self.paint.veined(stuff, tone, share),
            None => self.paint.of(stuff, x * CELL / STEP, z * CELL / STEP).0,
        }
    }

    /// Returns the shares of ground material a vertex of material `stuff` at `(x, z)` cells is drawn with:
    /// on the top those of the land there, which the terrain around draws, else those of soil or stone.
    pub fn strata(&self, stuff: u8, (x, z): (f32, f32)) -> [f32; 4] {
        self.paint.of(stuff, x * CELL / STEP, z * CELL / STEP).1
    }
}
