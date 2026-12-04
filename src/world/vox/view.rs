//! What a mesher reads of a region: its bricks around the one it meshes, the ground the region starts
//! from, and the ops that reach past its bricks, copied so that it can run on any thread.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::prelude::*;

use super::base::Base;
use super::brick::{Brick, holding, origin};
use super::grid::Field;
use super::op::Op;
use super::region::holds;

/// The parts of a region one brick is meshed from.
#[derive(Clone)]
pub struct View {
    /// The ground the region starts from.
    pub base: Arc<Base>,
    /// The bricks it holds around the brick meshed.
    pub bricks: HashMap<IVec3, Arc<Brick>>,
    /// The ops of the region with a shape, for the points no brick holds.
    pub ops: Arc<Vec<Op>>,
    /// The footprint of the region.
    pub foot: u64,
}

/// Returns the point `p` of the ground `base` once every op of `ops` that reaches it is applied.
pub fn replayed(base: &Base, ops: &[Op], p: IVec3) -> (i8, u8) {
    let reaches = |op: &&Op| {
        op.reach()
            .is_some_and(|(low, high)| p.cmpge(low).all() && p.cmple(high).all())
    };
    ops.iter()
        .filter(reaches)
        .fold(base.sample(p), |point, op| op.edit(p, point))
}

impl View {
    /// Returns the view of brick `brick` and its neighbours out of `bricks`.
    pub fn around(
        (base, ops, foot): (&Arc<Base>, &Arc<Vec<Op>>, u64),
        bricks: &HashMap<IVec3, Arc<Brick>>,
        brick: IVec3,
    ) -> Self {
        let near = (-1..=1)
            .flat_map(|x| (-1..=1).flat_map(move |y| (-1..=1).map(move |z| IVec3::new(x, y, z))));
        let held = near.filter_map(|by| Some((brick + by, bricks.get(&(brick + by))?.clone())));
        Self {
            base: base.clone(),
            bricks: held.collect(),
            ops: ops.clone(),
            foot,
        }
    }
}

impl Field for View {
    /// Returns a point from the brick that holds it, else from the ground and the ops.
    fn point(&self, p: IVec3) -> (i8, u8) {
        let brick = holding(p);
        match self.bricks.get(&brick) {
            Some(held) => held.get(p - origin(brick)),
            None => replayed(&self.base, &self.ops, p),
        }
    }

    /// Returns true when the footprint holds the column.
    fn open(&self, column: IVec2) -> bool {
        holds(self.foot, column)
    }

    /// Returns the height of the ground the region starts from.
    fn floor(&self, x: f32, z: f32) -> f32 {
        self.base.floor(x, z)
    }
}
