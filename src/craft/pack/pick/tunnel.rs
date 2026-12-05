//! Digging past the craters: a dig that goes deeper than a crater may, or that strikes dug ground,
//! carves a sphere out of a voxel region instead of stamping a crater. In a session the network sends
//! what the carve wrote to the other players.

use abstractions_net::wire::CarveRefusal;
use bevy::math::DVec3;

use super::dig::{dig_power, dug_mineral};
use super::tier::breaker;
use crate::craft::matter::Mineral;
use crate::craft::wield::Held;
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::Digs;
use crate::world::globe::Grain;
use crate::world::vox::tune::{CELL, FREE_REACH, START_DEPTH};
use crate::world::vox::{Op, RegionKey, Vox, locate};

/// Returns how deep planet position `pos` lies under the ground of `globe` before anyone dug it, in
/// metres: none above it.
pub fn sunk(globe: &Globe, pos: DVec3) -> f32 {
    let dir = pos.normalize_or(DVec3::Y);
    let ground = globe.radius() + f64::from(globe.height_seen(dir, Grain::Fine));
    (ground - pos.length()).max(0.0) as f32
}

/// Returns what a dig of `held` at planet position `pos` of `body` meets: how deep the ground there
/// is dug already, by its craters or under the first ground in a tunnel, and the stone the blow
/// reaches. The crack of the face and the dig itself both read it, so a dig that is refused is
/// refused at its first blow, and the ore that spills is the stone that cracked.
pub fn reached(
    globe: &Globe,
    digs: &Digs,
    (body, pos): (BodyId, DVec3),
    held: &Held,
) -> (f32, Mineral) {
    let depth = dig_power(breaker(held)).0;
    let dir = pos.normalize_or(DVec3::Y);
    let deep = digs
        .depth_at(body, dir, globe.radius())
        .max(sunk(globe, pos));
    let under = pos - dir * f64::from(depth);
    let mineral = dug_mineral(globe.record(), globe.seed(), under, deep + depth);
    (deep, mineral)
}

/// Carves a dig of `depth` metres at planet position `pos` of `body` into the regions of `vox` when it
/// strikes a region, or when `deep`, the depth already dug there, and the dig together pass the depth a
/// region starts at, and returns true. Returns false when the dig must stamp a crater instead: it stays
/// shallow, or it comes near a cube face edge. Returns why when the ground there takes no more cuts.
pub fn tunnel(
    globe: &Globe,
    (body, pos, depth): (BodyId, DVec3, f32),
    deep: f32,
    vox: &mut Vox,
    digs: &Digs,
) -> Result<bool, CarveRefusal> {
    let (key, local) = locate(pos, (globe.leaf_level(), globe.radius()));
    let struck = vox.covers(body, key, local.round().as_ivec3());
    if !struck && deep + depth <= START_DEPTH {
        return Ok(false);
    }
    if let Some(why) = vox.worn(body, key) {
        return Err(why);
    }
    let op = Op::Sphere {
        centre_q4: (local * 4.0).round().as_ivec3().to_array(),
        r_q4: (depth * FREE_REACH / CELL * 4.0).round() as u16,
    };
    Ok(vox.carve(globe, (body, key), op, digs).is_some())
}

/// Writes the op of a block or level dig, given in the lattice of region `key` of `body` on `globe`,
/// into the regions of `vox`: the one door every shaped dig goes through. Returns the op as written
/// into each region it changes, for a peer to replay, or nothing, with nothing written, when it would
/// reach near a cube face edge.
pub fn shape(
    globe: &Globe,
    (body, key): (BodyId, RegionKey),
    op: Op,
    vox: &mut Vox,
    digs: &Digs,
) -> Option<Vec<(RegionKey, Op)>> {
    vox.carve(globe, (body, key), op, digs)
}
