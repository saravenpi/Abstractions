//! How high each drawn point of the base stands above the ground under it, for the dust the hull shader
//! lays at the foot of what stands on the ground.

use std::collections::HashMap;

use bevy::prelude::*;

use super::lot::Lot;
use super::tune::RISE_CELL;

/// The height of the ground at the corners of the cells of [`RISE_CELL`] read so far, in the frame of the
/// base, so the ground is read once per cell for the whole base.
#[derive(Debug, Default, Clone)]
pub struct Floor {
    /// Height of the ground at each corner read, by its cell.
    cells: HashMap<IVec2, f32>,
}

impl Floor {
    /// Returns how high the point `p` of the frame of the base stands above the ground of `lot` under it,
    /// the ground read at the corners of the cell it lies in and blended between them.
    pub fn rise(&mut self, lot: &Lot, p: Vec3) -> f32 {
        let cell = p.xz() / RISE_CELL;
        let (low, t) = (cell.floor(), cell - cell.floor());
        let mut at = |dx: i32, dz: i32| {
            let key = low.as_ivec2() + IVec2::new(dx, dz);
            let corner = key.as_vec2() * RISE_CELL;
            *self
                .cells
                .entry(key)
                .or_insert_with(|| lot.ground(corner.x, corner.y))
        };
        let near = at(0, 0) + (at(1, 0) - at(0, 0)) * t.x;
        let far = at(0, 1) + (at(1, 1) - at(0, 1)) * t.x;
        p.y - (near + (far - near) * t.y)
    }
}
