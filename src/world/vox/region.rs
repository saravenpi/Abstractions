//! A region: the op log of one leaf chunk column and its footprint, the brick columns its voxel ground
//! draws in place of the height field.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::op::Op;
use super::tune::{BRICK, COLUMNS, PAD};
use crate::universe::BodyId;
use crate::world::digs::DigStamp;

/// The edits of one region and the columns it draws.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct Region {
    /// The ops, oldest first.
    pub ops: Vec<Op>,
    /// The brick columns it draws, bit `x * 8 + z` for column `(x, z)`.
    pub foot: u64,
}

/// Returns the bit of brick column `column` in a footprint, or nothing off the region.
pub fn bit(column: IVec2) -> Option<u64> {
    let inside = column.min_element() >= 0 && column.max_element() < COLUMNS;
    inside.then(|| 1u64 << (column.x * COLUMNS + column.y))
}

/// Returns true when `foot` holds brick column `column`.
pub fn holds(foot: u64, column: IVec2) -> bool {
    bit(column).is_some_and(|bit| foot & bit != 0)
}

/// Returns every brick column of footprint `foot`.
pub fn columns(foot: u64) -> impl Iterator<Item = IVec2> {
    let all = (0..COLUMNS).flat_map(|x| (0..COLUMNS).map(move |z| IVec2::new(x, z)));
    all.filter(move |column| holds(foot, *column))
}

/// Returns the brick columns of a region whose points the op `op` may change or a mesher may read
/// beside them, and the same columns with the ring around them: what the op touches and the footprint
/// it needs.
pub fn touched(op: &Op) -> (u64, u64) {
    let Some((low, high)) = op.reach() else {
        return (0, 0);
    };
    let low = (low.xz() - IVec2::splat(PAD)).div_euclid(IVec2::splat(BRICK));
    let high = (high.xz() + IVec2::splat(PAD)).div_euclid(IVec2::splat(BRICK));
    let mut cols = (0u64, 0u64);
    for x in low.x - 1..=high.x + 1 {
        for z in low.y - 1..=high.y + 1 {
            let column = IVec2::new(x, z);
            let core = column.cmpge(low).all() && column.cmple(high).all();
            let bit = bit(column).unwrap_or(0);
            cols.0 |= if core { bit } else { 0 };
            cols.1 |= bit;
        }
    }
    cols
}

impl Region {
    /// Takes in as craters the stamps of `stamps` it has not taken in yet, and returns how many it took.
    pub fn absorb(&mut self, stamps: &[DigStamp]) -> usize {
        let before = self.ops.len();
        for stamp in stamps {
            let crater = Op::Crater {
                dir: stamp.dir,
                radius: stamp.radius,
                depth: stamp.depth,
            };
            if !self.ops.contains(&crater) {
                self.ops.push(crater);
            }
        }
        self.ops.len() - before
    }

    /// Returns the craters the region took in, as the stamps of `planet` they were.
    pub fn craters(&self, planet: BodyId) -> Vec<DigStamp> {
        let stamp = |op: &Op| match *op {
            Op::Crater { dir, radius, depth } => Some(DigStamp {
                planet,
                dir,
                radius,
                depth,
            }),
            _ => None,
        };
        self.ops.iter().filter_map(stamp).collect()
    }
}
