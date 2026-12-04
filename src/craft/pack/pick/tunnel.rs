//! Digging past the craters: in single player a dig that goes deeper than a crater may, or that strikes
//! dug ground, carves a sphere out of a voxel region instead of stamping a crater.

use bevy::math::DVec3;
use bevy::prelude::*;

use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::Digs;
use crate::world::globe::Grain;
use crate::world::vox::tune::{CELL, FREE_REACH, START_DEPTH};
use crate::world::vox::{Op, Vox, locate};

/// Returns how deep planet position `pos` lies under the ground of `globe` before anyone dug it, in
/// metres: none above it.
pub fn sunk(globe: &Globe, pos: DVec3) -> f32 {
    let dir = pos.normalize_or(DVec3::Y);
    let ground = globe.radius() + f64::from(globe.height_seen(dir, Grain::Fine));
    (ground - pos.length()).max(0.0) as f32
}

/// Carves a dig of `depth` metres at planet position `pos` of `body` into the regions of `vox` when it
/// strikes a region, or when `deep`, the depth already dug there, and the dig together pass the depth a
/// region starts at. Returns false when the dig must stamp a crater instead: it stays shallow, or it
/// comes near a cube face edge.
pub fn tunnel(
    globe: &Globe,
    (body, pos, depth): (BodyId, DVec3, f32),
    deep: f32,
    vox: &mut Vox,
    digs: &Digs,
) -> bool {
    let (key, local) = locate(pos, (globe.leaf_level(), globe.radius()));
    let struck = vox.covers(body, key, local.round().as_ivec3());
    if !struck && deep + depth <= START_DEPTH {
        return false;
    }
    let op = Op::Sphere {
        centre_q4: (local * 4.0).round().as_ivec3().to_array(),
        r_q4: (depth * FREE_REACH / CELL * 4.0).round() as u16,
    };
    vox.carve(globe, (body, key), op, digs).is_some()
}
