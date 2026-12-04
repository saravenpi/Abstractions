//! Regions and their lattice: a region is one 64 m leaf chunk column of a cube face, and its points lie
//! on the face lattice the chunk meshes stand on, 0.5 m apart, with heights counted along the radius.

use std::f64::consts::FRAC_PI_4;

use bevy::math::{DVec2, DVec3, I64Vec2};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::tune::{CELL, REGION};
use crate::world::globe::{ChunkId, Face};

/// Grid cells of 2 m along one edge of a leaf, as the finest chunk mesh draws it.
const GRID: f64 = 32.0;

/// Lattice cells in one 2 m grid cell.
const PER_GRID: f64 = 4.0;

/// The name of a region: the face and the leaf chunk of that face it covers. The level is the leaf
/// level of its planet.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegionKey {
    /// Index of the face in [`Face::ALL`].
    pub face: u8,
    /// Column of the leaf on its face.
    pub x: u32,
    /// Row of the leaf on its face.
    pub y: u32,
}

impl RegionKey {
    /// Returns the key of leaf chunk `id`.
    pub fn of(id: ChunkId) -> Self {
        let face = Face::ALL.iter().position(|f| *f == id.face).unwrap_or(0);
        Self {
            face: face as u8,
            x: id.x,
            y: id.y,
        }
    }

    /// Returns the leaf chunk of this region on a planet whose leaves are at `level`.
    pub fn id(self, level: u8) -> ChunkId {
        ChunkId {
            face: Face::ALL[usize::from(self.face) % Face::ALL.len()],
            level,
            x: self.x,
            y: self.y,
        }
    }

    /// Returns the lattice point of the low corner of this region on its face.
    pub fn corner(self) -> I64Vec2 {
        I64Vec2::new(i64::from(self.x), i64::from(self.y)) * i64::from(REGION)
    }

    /// Returns the key of the region `by` leaves away on the same face.
    pub fn beside(self, by: IVec2) -> Self {
        Self {
            x: self.x.wrapping_add_signed(by.x),
            y: self.y.wrapping_add_signed(by.y),
            ..self
        }
    }
}

/// Returns the cube coordinate of lattice line `k`, counted from the cube centre out to `half`: the rule
/// of the vertex lattice of the meshes, so the 2 m vertices come out with the same bits.
fn axis(k: f64, half: f64) -> f64 {
    if k.abs() >= half {
        k.signum()
    } else {
        (k / half * FRAC_PI_4).tan()
    }
}

/// Returns the unit direction of lattice point `(x, z)` of region `key` on a planet whose leaves are at
/// `level`, in cells from the low corner of the region. Whole multiples of four cells give the bits the
/// chunk mesh gives its 2 m vertices.
pub fn dir(key: RegionKey, level: u8, x: f64, z: f64) -> DVec3 {
    let [normal, u, v] = key.id(level).face.axes();
    let half = (1u64 << level) as f64 * GRID;
    let a = 2.0 * (f64::from(key.x) * GRID + x / PER_GRID) - half;
    let b = 2.0 * (f64::from(key.y) * GRID + z / PER_GRID) - half;
    let cube = normal * half + u * a + v * b;
    DVec3::new(axis(cube.x, half), axis(cube.y, half), axis(cube.z, half)).normalize()
}

/// Returns the planet position of lattice point `p` of region `key`, the lattice of a planet of sea level
/// `radius` whose leaves are at `level`.
pub fn point(key: RegionKey, (level, radius): (u8, f64), p: Vec3) -> DVec3 {
    let height = f64::from(p.y) * f64::from(CELL);
    dir(key, level, f64::from(p.x), f64::from(p.z)) * (radius + height)
}

/// Returns the region that holds planet position `pos` and where it lies in its lattice, in cells, on a
/// planet of sea level `radius` whose leaves are at `level`.
pub fn locate(pos: DVec3, (level, radius): (u8, f64)) -> (RegionKey, DVec3) {
    let (face, u, v) = Face::locate(pos.normalize_or(DVec3::Y));
    let per = (1u64 << level) as f64 * GRID * PER_GRID * 0.5;
    let last = f64::from((1u32 << level) - 1);
    let global = DVec2::new((u + 1.0) * per, (v + 1.0) * per);
    let leaf = (global / f64::from(REGION))
        .floor()
        .clamp(DVec2::ZERO, DVec2::splat(last));
    let local = global - leaf * f64::from(REGION);
    let height = (pos.length() - radius) / f64::from(CELL);
    let id = ChunkId {
        face,
        level,
        x: leaf.x as u32,
        y: leaf.y as u32,
    };
    (RegionKey::of(id), DVec3::new(local.x, height, local.y))
}
