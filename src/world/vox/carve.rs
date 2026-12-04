//! Carving: an op written into every region it reaches. A region starts where an op first reaches it,
//! takes in the crater stamps of its leaf, and grows its footprint so that no op comes within a column of
//! its edge.

use bevy::prelude::*;

use super::key::{RegionKey, dir};
use super::op::Op;
use super::region::{Region, columns, holds, touched};
use super::store::Vox;
use super::tune::{BRICK, COLUMNS, EDGE_COLUMNS, REGION};
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::Digs;

/// Returns true when the brick column `column` of region `key`, counted from its low corner, lies far
/// enough from every edge of its face, on a planet whose leaves are at `level`.
fn clear_of_edges(key: RegionKey, level: u8, column: IVec2) -> bool {
    let across = (1i64 << level) * i64::from(COLUMNS);
    let at = key.corner() / i64::from(REGION / COLUMNS) + column.as_i64vec2();
    let low = at.min_element() >= EDGE_COLUMNS;
    low && at.max_element() < across - EDGE_COLUMNS
}

/// One region an op reaches: its key, the op in its lattice, whether the op changes its points, and the
/// footprint it needs there.
type Reached = (RegionKey, Op, bool, u64);

/// Returns the regions op `op`, given in the lattice of region `key`, reaches on a planet whose leaves
/// are at `level`, or nothing when one of them would come near a cube face edge.
fn reached(key: RegionKey, level: u8, op: Op) -> Option<Vec<Reached>> {
    let mut all = Vec::new();
    for by in (-1..=1).flat_map(|x| (-1..=1).map(move |y| IVec2::new(x, y))) {
        let there = key.beside(by);
        let moved = op.shifted(IVec3::new(-by.x, 0, -by.y) * REGION);
        let (core, foot) = touched(&moved);
        if foot == 0 {
            continue;
        }
        if !columns(foot).all(|column| clear_of_edges(there, level, column)) {
            return None;
        }
        all.push((there, moved, core != 0, foot));
    }
    Some(all)
}

impl Vox {
    /// Returns region `key` of `body` to change, made empty when it did not exist.
    pub(super) fn entry(&mut self, body: BodyId, key: RegionKey) -> &mut Region {
        self.bodies.entry(body).or_default().entry(key).or_default()
    }

    /// Returns true when lattice point `local` of region `key` of `body` lies in its footprint.
    pub fn covers(&self, body: BodyId, key: RegionKey, local: IVec3) -> bool {
        let column = local.xz().div_euclid(IVec2::splat(BRICK));
        self.region(body, key)
            .is_some_and(|region| holds(region.foot, column))
    }

    /// Writes `op`, given in the lattice of region `key` of `body` on `globe`, into every region it
    /// reaches. A region that starts, or whose footprint grows, takes in the stamps of `digs` that reach
    /// its leaf. Returns the op as written into each region it changes, for a peer to replay with
    /// [`Vox::push`], or nothing, and writes nothing, when it would reach near a cube face edge.
    pub fn carve(
        &mut self,
        globe: &Globe,
        (body, key): (BodyId, RegionKey),
        op: Op,
        digs: &Digs,
    ) -> Option<Vec<(RegionKey, Op)>> {
        let (level, radius) = (globe.leaf_level(), globe.radius());
        let reached = reached(key, level, op)?;
        for (there, moved, changes, foot) in &reached {
            let middle = dir(*there, level, 64.0, 64.0);
            let stamps = digs.near(body, middle, radius);
            let region = self.entry(body, *there);
            if region.foot | foot != region.foot {
                region.absorb(&stamps);
            }
            region.foot |= foot;
            region.ops.extend(changes.then_some(*moved));
        }
        self.recut(body);
        let written = reached.into_iter().filter(|r| r.2);
        Some(written.map(|(there, moved, ..)| (there, moved)).collect())
    }
}
