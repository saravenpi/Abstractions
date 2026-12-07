//! Opening the ground: a pit whose work is done is carved out of a voxel region, the half metre
//! around its lattice point, at any depth. In a session the network sends what the carve wrote to
//! the other players.

use abstractions_net::wire::CarveRefusal;
use bevy::math::DVec3;

use super::hollow::Pit;
use super::mode::pit;
use super::tune::PIT_Q4;
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::{DIG_RADIUS, DigStamp, Digs, dented};
use crate::world::globe::Grain;
use crate::world::vox::{Lit, Op, RegionKey, Vox};

/// Returns how deep planet position `pos` lies under the ground of `globe` before anyone dug it, in
/// metres: none above it.
pub fn sunk(globe: &Globe, pos: DVec3) -> f32 {
    let dir = pos.normalize_or(DVec3::Y);
    let ground = globe.radius() + f64::from(globe.height_seen(dir, Grain::Fine));
    (ground - pos.length()).max(0.0) as f32
}

/// Carves `pit` out of the regions of `vox`: a sphere half a cell wide around its lattice point,
/// which turns that point alone to air. Returns false, with nothing written, where it would reach
/// near a cube face edge, and why when the ground there takes no more cuts.
pub fn tunnel(globe: &Globe, pit: &Pit, vox: &mut Vox, digs: &Digs) -> Result<bool, CarveRefusal> {
    if let Some(why) = vox.worn(pit.body, pit.key) {
        return Err(why);
    }
    let op = Op::Sphere {
        centre_q4: (pit.at * 4).to_array(),
        r_q4: PIT_Q4,
    };
    Ok(vox.carve(globe, (pit.body, pit.key), op, digs).is_some())
}

/// Opens the pit a freeform blow at planet position `pos` of `body` on `globe` broke into, read
/// through the crater stamps `digs` and the living regions `lit`: carves it out of the regions of
/// `vox` when `carves`, and returns nothing. Where it may not carve, beside a cave mouth, with no
/// regions or near a cube face edge, returns the crater of the same volume to stamp, rounded to the
/// `f32` direction the network carries so every player holds the same stamp. Returns why when the
/// ground there takes no more cuts.
pub fn open(
    globe: &Globe,
    (body, pos): (BodyId, DVec3),
    (lit, digs, vox): (Option<&Lit>, &Digs, Option<&mut Vox>),
    carves: bool,
) -> Result<Option<DigStamp>, CarveRefusal> {
    let empty = Vox::default();
    let dent = pit(
        globe,
        digs,
        (vox.as_deref().unwrap_or(&empty), lit),
        (body, pos),
    );
    let carved = match vox.filter(|_| carves) {
        Some(vox) => tunnel(globe, &dent.pit, vox, digs)?,
        None => false,
    };
    let stamp = DigStamp {
        planet: body,
        dir: pos.normalize_or(DVec3::Y).as_vec3().as_dvec3().to_array(),
        radius: DIG_RADIUS,
        depth: dented(dent.volume),
    };
    Ok((!carved).then_some(stamp))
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
