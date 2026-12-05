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
use crate::world::digs::{DigStamp, Digs};
use crate::world::{Globe, Planet};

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
    /// [`Vox::push`], or nothing, and writes nothing, when it would reach near a cube face edge, or when
    /// a region it cuts or starts takes no more: see [`Vox::worn`].
    pub fn carve(
        &mut self,
        globe: &Globe,
        (body, key): (BodyId, RegionKey),
        op: Op,
        digs: &Digs,
    ) -> Option<Vec<(RegionKey, Op)>> {
        let (level, radius) = (globe.leaf_level(), globe.radius());
        let reached = reached(key, level, op)?;
        let counted = |r: &Reached| r.2 || self.region(body, r.0).is_none();
        if reached
            .iter()
            .any(|r| counted(r) && self.worn(body, r.0).is_some())
        {
            return None;
        }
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

/// Returns the regions of `body` on `globe` that lack a stamp of `digs` reaching their leaf, each with
/// the stamps that reach it.
fn lacking(vox: &Vox, globe: &Globe, body: BodyId, digs: &Digs) -> Vec<(RegionKey, Vec<DigStamp>)> {
    let (level, radius) = (globe.leaf_level(), globe.radius());
    let near = |key: &RegionKey| digs.near(body, dir(*key, level, 64.0, 64.0), radius);
    let lacks = |(key, region): (&RegionKey, &Region)| {
        let stamps = near(key);
        let taken = region.craters(body);
        let new = stamps.iter().any(|stamp| !taken.contains(stamp));
        new.then_some((*key, stamps))
    };
    vox.regions(body).filter_map(lacks).collect()
}

/// Takes into the regions of the streamed planet the crater stamps pressed beside or over them since
/// they started: a crater dug at the edge of a region, or by a peer, lowers the height field under the
/// seam, and the region must lower its own ground with it or a gap opens between the two.
/// A region a peer sent comes without its craters and takes them in here too, so every machine ends
/// with the same ones.
pub fn take_in(mut vox: ResMut<Vox>, digs: Res<Digs>, planet: Res<Planet>) {
    let lacking = lacking(&vox, &planet.globe, planet.body, &digs);
    for (key, stamps) in lacking {
        vox.entry(planet.body, key).absorb(&stamps);
    }
}
