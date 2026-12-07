//! A beam that spalls the ground: the mining laser of a ship takes the ground a bite at a time,
//! through the same dig path as a pick. A bite stamps a crater, or carves dug ground where the
//! ground is dug deep already, so the network sends it to every player as it sends a pick's dig,
//! and the stone of the spot falls free as a heap beside it.
//!
//! The beam knows no tier: heat cracks any stone. It keeps to every rule of where the ground may be
//! dug: the base, the caves and their mouths, and ground dug out. Ice it melts or sublimates frees
//! no heap and throws no clods: it leaves as water or vapour.
//!
//! Anything else that cuts the ground from afar, such as the rock of an asteroid once it has a
//! ground of its own, plugs in here: [`stone_at`] says what the next bite frees and [`bite`] takes
//! it.

use abstractions_net::wire::CarveRefusal;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::dig::dig_clods;
use super::limit::{kept, sealed};
use super::strike::struck;
use super::tune::BITE;
use crate::craft::ground::Spill;
use crate::craft::matter::Mineral;
use crate::effects::Fling;
use crate::home::Base;
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs, TerrainDug};
use crate::world::vox::tune::{CELL, FREE_REACH, START_DEPTH};
use crate::world::vox::{Op, Vox, locate, worn_words};
use crate::world::{Globe, Terrain};

/// What a bite writes: the craters, the dug ground, the craters told to the network, the heap that
/// falls free and the clods thrown.
pub type Writes<'a, 'w> = (
    &'a mut Digs,
    Option<&'a mut Vox>,
    &'a mut MessageWriter<'w, TerrainDug>,
    &'a mut MessageWriter<'w, Spill>,
    &'a mut MessageWriter<'w, Fling>,
);

/// Returns the volume in cubic metres a carve of `depth` metres takes out of a face.
fn carved(depth: f32) -> f32 {
    2.0 / 3.0 * std::f32::consts::PI * (depth * FREE_REACH).powi(3)
}

/// Carves a sphere for one beam bite when digging deep, or returns false to stamp a shallow crater.
fn tunnel(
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

/// Returns the stone a bite at planet position `pos` of `body` frees on the ground `terrain` shows.
pub fn stone_at(terrain: &Terrain, digs: &Digs, (body, pos): (BodyId, DVec3)) -> Mineral {
    struck(terrain.globe(), digs, (body, pos), BITE.0).mineral
}

/// Returns the crater of a bite at `pos` of `body`, rounded to the `f32` the network carries.
fn crater(body: BodyId, pos: DVec3) -> DigStamp {
    DigStamp {
        planet: body,
        dir: pos.normalize_or(DVec3::Y).as_vec3().as_dvec3().to_array(),
        radius: BITE.1,
        depth: BITE.0,
    }
}

/// Returns the cubic metres a beam must spall for one bite: the volume of its crater.
pub fn need() -> f32 {
    crater(BodyId::default(), DVec3::Y).volume()
}

/// Stamps the crater of a bite at `pos` of `body`, tells it, and returns the cubic metres it took.
fn stamp(body: BodyId, pos: DVec3, digs: &mut Digs, dug: &mut MessageWriter<TerrainDug>) -> f32 {
    let stamp = crater(body, pos);
    digs.push(stamp);
    dug.write(TerrainDug(stamp));
    stamp.volume()
}

/// Takes one bite of the ground at planet position `pos` of `body`, seen at `at` in render space
/// with the local up `up`: carves or stamps it, spills its stone beside it, as heavy as the ground
/// it took out, and throws clods, unless
/// the stone is ice, which the beam turned to water or vapour.
/// Returns the stone freed, or the words why the ground there stays whole.
pub fn bite(
    (body, pos): (BodyId, DVec3),
    (at, up): (Vec3, Vec3),
    (terrain, base): (&Terrain, Option<&Base>),
    (digs, vox, dug, spills, flings): Writes,
) -> Result<Mineral, &'static str> {
    if let Some(words) = kept(base, (terrain, body), pos) {
        return Err(words);
    }
    let globe = terrain.globe();
    let hit = struck(globe, digs, (body, pos), BITE.0);
    if let Some(words) = sealed(terrain, pos, hit.deep + BITE.0 > START_DEPTH) {
        return Err(words);
    }
    let tunnelled = vox.map_or(Ok(false), |vox| {
        tunnel(globe, (body, pos, BITE.0), hit.deep, vox, digs)
    });
    let volume = match tunnelled {
        Err(why) => return Err(worn_words(why)),
        Ok(false) => stamp(body, pos, digs, dug),
        Ok(true) => carved(BITE.0),
    };
    if hit.mineral != Mineral::Ice {
        let stack = super::ore(hit.mineral, volume);
        spills.write(Spill { at, stack });
        flings.write_batch(dig_clods(hit.mineral, at, up));
    }
    Ok(hit.mineral)
}
