//! What sets one placed plant apart from the others that share its look: a little warmer or cooler, lighter or
//! darker, its crown bent a little its own way. It is baked into the near meshes of a chunk as they are merged,
//! so it costs no draw and no memory per plant.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::recipe::jitter;
use crate::world::propmesh::tune::{BEND, HUE, VALUE};
use crate::world::scatter::Placement;

/// How one placed plant differs from the look it shares.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Own {
    /// Factors on the linear RGB of its leaves.
    pub leaf: [f32; 3],
    /// Factors on the linear RGB of its wood.
    pub wood: [f32; 3],
    /// How its crown bends, in metres of its look per square metre of height over the ground: a corner `y`
    /// metres up moves by `bend * y * y`, so its foot stays in its collider.
    pub bend: Vec3,
}

impl Own {
    /// Returns what sets the plant placed by `p` apart, drawn from its place and its yaw, so the same plant
    /// looks the same on every machine and every time its chunk is built: its value by up to [`VALUE`], its
    /// leaves warmer or cooler by up to [`HUE`], its wood half as much in value only, and its crown bent
    /// towards a side of its own by half to all of [`BEND`].
    pub fn of(p: &Placement) -> Self {
        let seed = p.pos.x.to_bits()
            ^ p.pos.z.to_bits().rotate_left(16)
            ^ p.yaw.to_bits().wrapping_mul(0x9E37_79B9);
        let value = 1.0 + VALUE * jitter(seed, 1);
        let hue = HUE * jitter(seed, 2);
        let (turn, lean) = (jitter(seed, 3) * PI, BEND * (0.75 + 0.25 * jitter(seed, 4)));
        Self {
            leaf: [value * (1.0 + hue), value, value * (1.0 - hue)],
            wood: [1.0 + 0.5 * (value - 1.0); 3],
            bend: Vec3::new(turn.cos(), 0.0, turn.sin()) * lean,
        }
    }
}
