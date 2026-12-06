//! The form of a mineral node: which of the shared variants a node shows, whether it is drawn whole or
//! broken, and the corners of its foot, read by the seat that sets the node on the rock.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::world::caves::tune::BROKEN_LEFT;
use crate::world::propmesh::VARIANTS;
use crate::world::propmesh::tune::HOST_LUMP;

/// Corners of the ring of the foot of a node.
const FOOT_SIDES: usize = 8;

/// Share of the half size of the host lump the ring of the foot lies at: inside the rim where the lump
/// meets the rock, so a foot that rests marks a lump that rests. Unit: none.
const FOOT_IN: f32 = 0.85;

/// Returns which shared variant the node of seed `seed` shows.
pub(crate) fn variant(seed: u64) -> usize {
    (seed % VARIANTS as u64) as usize
}

/// Returns true when a node with `left` of its mass left is drawn whole, false once it is broken.
pub(crate) fn whole(left: f32) -> bool {
    left >= BROKEN_LEFT
}

/// Returns the corners of the foot of a node at unit scale, on the plane it grows from: what must lie in the
/// rock for the node not to float.
pub(crate) fn node_foot() -> Vec<Vec3> {
    let [x, _, z] = HOST_LUMP;
    (0..FOOT_SIDES)
        .map(|k| {
            let a = TAU * k as f32 / FOOT_SIDES as f32;
            Vec3::new(a.cos() * x, 0.0, a.sin() * z) * FOOT_IN
        })
        .collect()
}
