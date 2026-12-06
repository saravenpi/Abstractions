//! A region brought to life near the player: its base and its bricks, kept up with its op log one op
//! at a time, and the bricks each change leaves to mesh again.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bevy::prelude::*;

use super::base::Base;
use super::brick::{Brick, origin};
use super::embed::Site;
use super::op::Op;
use super::region::{Region, columns, holds};
use super::tune::{BRICK, COLUMNS, PAD};
use super::view::{View, replayed};
use crate::universe::BodyId;
use crate::world::Globe;

/// A region with its bricks.
pub struct Live {
    /// Where its lattice lies.
    pub site: Site,
    /// The ground it starts from.
    pub base: Arc<Base>,
    /// Its bricks.
    pub bricks: HashMap<IVec3, Arc<Brick>>,
    /// Its ops with a shape, applied to the bricks.
    pub ops: Arc<Vec<Op>>,
    /// How many ops of the log the bricks hold.
    pub applied: usize,
    /// How many times an op was taken out of the log the bricks were built from.
    pub taken: u32,
    /// How many craters the base holds.
    pub craters: usize,
    /// The footprint the bricks cover.
    pub foot: u64,
    /// The footprints of the region and of the regions around it the bricks were meshed against.
    pub feet: [u64; 9],
}

/// Returns true when the points brick `brick` is meshed from reach into the box from `low` to `high`.
fn reads(brick: IVec3, (low, high): (IVec3, IVec3)) -> bool {
    let from = origin(brick) - IVec3::splat(PAD);
    let to = origin(brick) + IVec3::splat(BRICK + PAD);
    from.cmple(high).all() && to.cmpge(low).all()
}

/// Returns the first and the last brick of column `column` that the surface of `base` and the reach of
/// `ops` may cross.
fn range(base: &Base, ops: &[Op], column: IVec2) -> (i32, i32) {
    let low = column * BRICK;
    let corner = low.as_vec2();
    let probes = (0..=4).flat_map(|i| (0..=4).map(move |j| Vec2::new(i as f32, j as f32) * 4.0));
    let heights: Vec<f32> = probes
        .map(|at| base.floor(corner.x + at.x, corner.y + at.y))
        .collect();
    let least = heights.iter().copied().fold(f32::INFINITY, f32::min);
    let most = heights.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let (mut bottom, mut top) = (least.floor() as i32 - PAD - 1, most.ceil() as i32 + PAD + 1);
    let area = (low - IVec2::splat(PAD), low + IVec2::splat(BRICK + PAD));
    for (l, h) in ops.iter().filter_map(|op| op.reach()) {
        if l.xz().cmple(area.1).all() && h.xz().cmpge(area.0).all() {
            (bottom, top) = (bottom.min(l.y), top.max(h.y));
        }
    }
    (bottom.div_euclid(BRICK), top.div_euclid(BRICK))
}

impl Live {
    /// Builds region `key` of `body` on `globe` at `site`, with every brick of its footprint, meshed
    /// against footprints `feet` of the region and the regions around it.
    pub fn warm(
        globe: &Arc<Globe>,
        body: BodyId,
        (region, feet): (&Region, [u64; 9]),
        site: Site,
    ) -> Self {
        let craters = region.craters(body);
        let base = Arc::new(Base::of(globe, site.key, &craters));
        let ops: Vec<Op> = region
            .ops
            .iter()
            .filter(|op| op.shape().is_some())
            .copied()
            .collect();
        let mut live = Self {
            site,
            base,
            bricks: HashMap::new(),
            ops: Arc::new(ops),
            applied: region.ops.len(),
            taken: region.taken,
            craters: craters.len(),
            foot: region.foot,
            feet,
        };
        live.fill();
        live
    }

    /// Adds the bricks the footprint lacks, built from the base and every op, and returns them.
    fn fill(&mut self) -> HashSet<IVec3> {
        let mut made = HashSet::new();
        for column in columns(self.foot) {
            let (bottom, top) = range(&self.base, &self.ops, column);
            for y in bottom..=top {
                let key = IVec3::new(column.x, y, column.y);
                if self.bricks.contains_key(&key) {
                    continue;
                }
                let brick = Brick::of(key, |p| replayed(&self.base, &self.ops, p));
                self.bricks.insert(key, Arc::new(brick));
                made.insert(key);
            }
        }
        made
    }

    /// Brings the bricks up to the log and the footprint of `region` and footprints `feet` of the regions
    /// around it, and returns the bricks to mesh again, or nothing when its craters changed or its log
    /// lost ops the server refused, even with as many new ops after, and the region must be warmed again.
    pub fn catch_up(&mut self, (region, feet): (&Region, [u64; 9])) -> Option<HashSet<IVec3>> {
        let craters = region.ops.iter().filter(|op| op.shape().is_none()).count();
        let fresh = region.ops.get(self.applied..)?;
        if craters != self.craters || region.taken != self.taken {
            return None;
        }
        let mut dirty = HashSet::new();
        for op in fresh.iter().filter(|op| op.shape().is_some()) {
            Arc::make_mut(&mut self.ops).push(*op);
            dirty.extend(self.apply(op));
        }
        let by = |at: usize| IVec2::new(at as i32 / 3 - 1, at as i32 % 3 - 1) * COLUMNS;
        let moved =
            (0..9).flat_map(|at| columns(self.feet[at] ^ feet[at]).map(move |c| c + by(at)));
        let moved: Vec<IVec2> = moved.collect();
        (self.foot, self.feet, self.applied) = (region.foot, feet, region.ops.len());
        dirty.extend(self.fill());
        let near = |key: &&IVec3| {
            moved
                .iter()
                .any(|c| (key.xz() - *c).abs().max_element() <= 1)
        };
        dirty.extend(self.bricks.keys().filter(near).copied().collect::<Vec<_>>());
        Some(
            dirty
                .into_iter()
                .filter(|key| holds(self.foot, key.xz()))
                .collect(),
        )
    }

    /// Applies `op` to every brick it reaches and returns the bricks whose mesh reads a point it changed.
    fn apply(&mut self, op: &Op) -> Vec<IVec3> {
        let Some(reach) = op.reach() else {
            return Vec::new();
        };
        let mut dirty = Vec::new();
        for (key, brick) in self.bricks.iter_mut() {
            if !reads(*key, reach) {
                continue;
            }
            op.apply(*key, Arc::make_mut(brick));
            dirty.push(*key);
        }
        dirty
    }

    /// Returns what the mesher reads to mesh brick `brick`.
    pub fn view(&self, brick: IVec3) -> View {
        View::around((&self.base, &self.ops, self.feet), &self.bricks, brick)
    }

    /// Returns the distance and the material of lattice point `p`.
    pub fn point(&self, p: IVec3) -> (i8, u8) {
        let key = p.div_euclid(IVec3::splat(BRICK));
        match self.bricks.get(&key) {
            Some(brick) => brick.get(p - origin(key)),
            None => replayed(&self.base, &self.ops, p),
        }
    }
}
