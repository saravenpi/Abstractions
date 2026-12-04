//! What a shaped dig is aimed at: the block behind a face, snapped to even lattice cells so that
//! neighbouring blocks tile, or the column of a level dig on its locked height. The cells each one
//! reaches are listed here too, for the gates and the costs.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::tune::{BEHIND, BLOCK, LEVEL_RADIUS};
use super::{DigMode, Digging};
use crate::world::vox::tune::{CELL, LEVEL_DOWN, LEVEL_UP};
use crate::world::vox::{Mode, Op, RegionKey, locate, matter};

/// What a shaped dig is aimed at: a region and a point of its lattice, the low corner of a block or
/// the centre of a levelled column on its height.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    /// The region whose lattice the point is counted in.
    pub key: RegionKey,
    /// The lattice point, in cells from the low corner of the region and above sea level.
    pub at: IVec3,
}

/// Returns the block behind planet position `hit` on a face whose unit normal is `normal`, on a
/// planet of leaf level and sea level radius `scale`: the 1 m block that holds the point a quarter
/// of a metre behind the face.
pub fn block_target(hit: DVec3, normal: DVec3, scale: (u8, f64)) -> Target {
    let (key, local) = locate(hit - normal * BEHIND, scale);
    let block = f64::from(BLOCK);
    let at = ((local / block).floor() * block).as_ivec3();
    Target { key, at }
}

/// Returns the height of planet position `pos` in lattice cells above the sea level `radius`,
/// snapped to the nearest cell: half a metre.
pub fn level_height(pos: DVec3, radius: f64) -> i32 {
    ((pos.length() - radius) / f64::from(CELL)).round() as i32
}

/// Returns the column a level dig at planet position `hit` levels at `height` cells above sea level,
/// on a planet of leaf level and sea level radius `scale`.
pub fn level_target(hit: DVec3, height: i32, scale: (u8, f64)) -> Target {
    let (key, local) = locate(hit, scale);
    let at = local.round().as_ivec3().with_y(height);
    Target { key, at }
}

impl Target {
    /// Returns the op that carves this block.
    pub fn block(&self) -> Op {
        Op::Box {
            min: self.at.to_array(),
            max: (self.at + IVec3::splat(BLOCK)).to_array(),
            mode: Mode::Carve,
        }
    }

    /// Returns the op that levels this column and fills under it with stone.
    pub fn level(&self) -> Op {
        Op::Level {
            centre: self.at.to_array(),
            radius: LEVEL_RADIUS as u16,
            fill: matter::STONE,
        }
    }

    /// Returns the cells of this block, each by its low corner and true: every one is carved.
    pub fn block_cells(&self) -> impl Iterator<Item = (IVec3, bool)> + use<> {
        let at = self.at;
        let side = 0..BLOCK;
        let flat = side
            .clone()
            .flat_map(move |x| (0..BLOCK).map(move |z| (x, z)));
        flat.flat_map(move |(x, z)| side.clone().map(move |y| (at + IVec3::new(x, y, z), true)))
    }

    /// Returns the cells of this column, each by its low corner, column after column: true for a
    /// cell above the height, which is carved, false for one under it, which is filled.
    pub fn level_cells(&self) -> impl Iterator<Item = (IVec3, bool)> + use<> {
        let at = self.at;
        let across = -LEVEL_RADIUS..LEVEL_RADIUS;
        let flat = across
            .clone()
            .flat_map(move |x| across.clone().map(move |z| (x, z)));
        let inside = |(x, z): &(i32, i32)| {
            let (x, z) = (2 * x + 1, 2 * z + 1);
            x * x + z * z <= 4 * LEVEL_RADIUS * LEVEL_RADIUS
        };
        flat.filter(inside).flat_map(move |(x, z)| {
            (-LEVEL_DOWN..LEVEL_UP).map(move |y| (at + IVec3::new(x, y, z), y >= 0))
        })
    }
}

impl Digging {
    /// Takes a blow of `mode` at planet position `pos`, on a planet of leaf level and sea level
    /// radius `scale`, and returns what it works on with its op. The first blow of a level dig
    /// locks the height struck and works on nothing; the later ones level the column struck at
    /// that height. A block dig takes the block the crosshair rests on, else the one under the blow.
    pub fn struck(&mut self, mode: DigMode, pos: DVec3, scale: (u8, f64)) -> Option<(Target, Op)> {
        match (mode, self.level) {
            (DigMode::Level, None) => {
                self.level = Some(level_height(pos, scale.1));
                None
            }
            (DigMode::Level, Some(height)) => {
                let target = level_target(pos, height, scale);
                Some((target, target.level()))
            }
            _ => {
                let under = || block_target(pos, pos.normalize_or(DVec3::Y), scale);
                let target = self.aim.unwrap_or_else(under);
                Some((target, target.block()))
            }
        }
    }
}
