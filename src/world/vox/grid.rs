//! The points the mesher reads around one brick, two past each side, copied out of the region once so
//! that every cell reads them from one flat list.

use bevy::prelude::*;

use super::brick::origin;
use super::op::span;
use super::tune::{BRICK, PAD};

/// What the mesher reads of a region.
pub trait Field {
    /// Returns the distance, in 1/32 cells and negative in solid ground, and the material of lattice
    /// point `p`.
    fn point(&self, p: IVec3) -> (i8, u8);
    /// Returns true when the region draws brick column `column`.
    fn open(&self, column: IVec2) -> bool;
    /// Returns the height, in cells, of the ground the region starts from at `(x, z)` cells: what the
    /// height field draws there.
    fn floor(&self, x: f32, z: f32) -> f32;
    /// Returns lattice point `p` of the ground the region starts from, before any op.
    fn ground(&self, p: IVec3) -> (i8, u8);
}

/// The points around one brick.
pub struct Grid {
    /// The lattice point of the first point held.
    first: IVec3,
    /// The distance of each point.
    d: Vec<i8>,
    /// The material of each point.
    m: Vec<u8>,
    /// Whether each point is still that of the ground the region starts from.
    kept: Vec<bool>,
}

/// Points held along each axis: the brick and [`PAD`] more on each side.
const SIDE: i32 = BRICK + 2 * PAD + 1;

impl Grid {
    /// Cells along each axis that may hold a vertex: the brick and one more on each side.
    pub const CELLS: i32 = BRICK + 2;

    /// Reads the points around brick `brick` of `field`.
    pub fn read(field: &dyn Field, brick: IVec3) -> Self {
        let first = origin(brick) - IVec3::splat(PAD);
        let count = (SIDE * SIDE * SIDE) as usize;
        let (mut d, mut m) = (Vec::with_capacity(count), Vec::with_capacity(count));
        let mut kept = Vec::with_capacity(count);
        for p in span(first, first + IVec3::splat(SIDE - 1)) {
            let (distance, stuff) = field.point(p);
            d.push(distance);
            m.push(stuff);
            kept.push(field.ground(p) == (distance, stuff));
        }
        Self { first, d, m, kept }
    }

    /// Returns the distance and the material of lattice point `p`, held to the points read, and whether
    /// it is still that of the ground the region starts from.
    pub fn at(&self, p: IVec3) -> (i8, u8, bool) {
        let r = (p - self.first).clamp(IVec3::ZERO, IVec3::splat(SIDE - 1));
        let i = ((r.x * SIDE + r.y) * SIDE + r.z) as usize;
        (self.d[i], self.m[i], self.kept[i])
    }

    /// Returns true when no op changed any corner of cell `c`: its surface is the ground the region
    /// starts from.
    pub fn kept(&self, c: IVec3) -> bool {
        span(c, c + IVec3::ONE).all(|p| self.at(p).2)
    }

    /// Returns the index of cell `c` in a list of the cells that may hold a vertex.
    pub fn cell(&self, c: IVec3) -> usize {
        let r = (c - self.first - IVec3::splat(PAD - 1))
            .clamp(IVec3::ZERO, IVec3::splat(Self::CELLS - 1));
        ((r.x * Self::CELLS + r.y) * Self::CELLS + r.z) as usize
    }
}
