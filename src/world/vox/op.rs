//! Edits of the dug ground: whole-cell ops in the lattice of one region. The same ops in the same order
//! give the same bricks on every machine.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::brick::{Brick, index, origin};
use super::sdf::{cuboid, levelled, shaped, sphere};
use super::tune::{BRICK, FALLOFF, LEVEL_DOWN, LEVEL_UP};

/// Whether a box takes ground away or puts it back.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Takes the ground inside the box away.
    Carve,
    /// Fills the box with solid ground of this material.
    Fill(u8),
}

/// One edit of a region, in lattice cells counted from the low corner of the region.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub enum Op {
    /// A box between two lattice points, carved or filled: block mode.
    Box {
        /// Low corner.
        min: [i32; 3],
        /// High corner.
        max: [i32; 3],
        /// Carve or fill.
        mode: Mode,
    },
    /// A sphere carved out: freeform digging. Its centre and radius are in quarter cells.
    Sphere {
        /// Centre, in quarter cells.
        centre_q4: [i32; 3],
        /// Radius, in quarter cells.
        r_q4: u16,
    },
    /// A column levelled at the height of its centre: carved above, filled with `fill` under.
    Level {
        /// Centre of the column on the level height.
        centre: [i32; 3],
        /// Radius of the column, in cells.
        radius: u16,
        /// Material laid under the level.
        fill: u8,
    },
    /// A crater stamp of the height field the region took in when it started: it lowers the ground the
    /// region starts from, never the ops after it.
    Crater {
        /// Unit direction of the centre from the centre of the planet.
        dir: [f64; 3],
        /// Radius along the surface, in metres.
        radius: f32,
        /// Depth at the centre, in metres.
        depth: f32,
    },
}

impl Op {
    /// Returns the lattice points at the corners of the box the shape of the op lies in, or nothing for a
    /// crater, which has no shape of its own.
    pub fn shape(&self) -> Option<(IVec3, IVec3)> {
        match *self {
            Op::Box { min, max, .. } => Some((IVec3::from(min), IVec3::from(max))),
            Op::Sphere { centre_q4, r_q4 } => {
                let (c, r) = (IVec3::from(centre_q4), i32::from(r_q4));
                let low = (c - IVec3::splat(r)).div_euclid(IVec3::splat(4));
                Some((low, (c + IVec3::splat(r + 3)).div_euclid(IVec3::splat(4))))
            }
            Op::Level { centre, radius, .. } => {
                let (c, r) = (IVec3::from(centre), i32::from(radius));
                let low = c - IVec3::new(r, LEVEL_DOWN, r);
                Some((low, c + IVec3::new(r, LEVEL_UP, r)))
            }
            Op::Crater { .. } => None,
        }
    }

    /// Returns the corners of the box of lattice points whose stored distance the op may change.
    pub fn reach(&self) -> Option<(IVec3, IVec3)> {
        let (low, high) = self.shape()?;
        Some((low - IVec3::splat(FALLOFF), high + IVec3::splat(FALLOFF)))
    }

    /// Returns the op moved by `by` cells: the same edit in the lattice of a region `by` cells away.
    pub fn shifted(self, by: IVec3) -> Op {
        let moved = |at: [i32; 3], scale: i32| (IVec3::from(at) + by * scale).to_array();
        match self {
            Op::Box { min, max, mode } => Op::Box {
                min: moved(min, 1),
                max: moved(max, 1),
                mode,
            },
            Op::Sphere { centre_q4, r_q4 } => Op::Sphere {
                centre_q4: moved(centre_q4, 4),
                r_q4,
            },
            Op::Level {
                centre,
                radius,
                fill,
            } => Op::Level {
                centre: moved(centre, 1),
                radius,
                fill,
            },
            crater @ Op::Crater { .. } => crater,
        }
    }

    /// Returns the point `point` at lattice point `p` once this op is applied to it.
    pub fn edit(&self, p: IVec3, point: (i8, u8)) -> (i8, u8) {
        match *self {
            Op::Box { min, max, mode } => shaped(cuboid(p, min.into(), max.into()), mode, point),
            Op::Sphere { centre_q4, r_q4 } => {
                let s = sphere(p, centre_q4.into(), i32::from(r_q4));
                shaped(s, Mode::Carve, point)
            }
            Op::Level {
                centre,
                radius,
                fill,
            } => levelled(p, (centre.into(), i32::from(radius)), fill, point),
            Op::Crater { .. } => point,
        }
    }

    /// Applies the op to brick `key` and returns true when any of its points changed.
    pub fn apply(&self, key: IVec3, brick: &mut Brick) -> bool {
        let Some((low, high)) = self.reach() else {
            return false;
        };
        let at = origin(key);
        let from = (low - at).max(IVec3::ZERO);
        let to = (high - at).min(IVec3::splat(BRICK - 1));
        let mut changed = false;
        for local in span(from, to) {
            let i = index(local);
            let was = (brick.d[i], brick.m[i]);
            let now = self.edit(at + local, was);
            (brick.d[i], brick.m[i]) = now;
            changed |= now != was;
        }
        changed
    }
}

/// Returns every lattice point of the box from `from` to `to`, both included: none when it is empty.
pub fn span(from: IVec3, to: IVec3) -> impl Iterator<Item = IVec3> {
    let (xs, ys, zs) = (from.x..=to.x, from.y..=to.y, from.z..=to.z);
    xs.flat_map(move |x| {
        let zs = zs.clone();
        ys.clone()
            .flat_map(move |y| zs.clone().map(move |z| IVec3::new(x, y, z)))
    })
}
