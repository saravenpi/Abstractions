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

use bevy::math::DVec3;
use bevy::prelude::*;

use super::dig::dig_clods;
use super::limit::{kept, sealed};
use super::strike::struck;
use super::tune::BITE;
use super::tunnel::tunnel;
use crate::craft::ground::Spill;
use crate::craft::matter::Mineral;
use crate::effects::Fling;
use crate::home::Base;
use crate::universe::BodyId;
use crate::world::Terrain;
use crate::world::digs::{DIG_RADIUS, DigStamp, Digs, TerrainDug};
use crate::world::vox::tune::START_DEPTH;
use crate::world::vox::{Vox, worn_words};

/// What a bite writes: the craters, the dug ground, the craters told to the network, the heap that
/// falls free and the clods thrown.
pub type Writes<'a, 'w> = (
    &'a mut Digs,
    Option<&'a mut Vox>,
    &'a mut MessageWriter<'w, TerrainDug>,
    &'a mut MessageWriter<'w, Spill>,
    &'a mut MessageWriter<'w, Fling>,
);

/// Returns the stone a bite at planet position `pos` of `body` frees on the ground `terrain` shows.
pub fn stone_at(terrain: &Terrain, digs: &Digs, (body, pos): (BodyId, DVec3)) -> Mineral {
    struck(terrain.globe(), digs, (body, pos), BITE.0).mineral
}

/// Returns the cubic metres of `stone` a beam must spall for one bite: the volume of the ore it
/// frees.
pub fn need(stone: Mineral) -> f32 {
    super::ore(stone, BITE.1).mass / stone.material().density
}

/// Stamps a crater of a bite at `pos` of `body`, rounded to the `f32` the network carries, and
/// tells it.
fn stamp(body: BodyId, pos: DVec3, digs: &mut Digs, dug: &mut MessageWriter<TerrainDug>) {
    let stamp = DigStamp {
        planet: body,
        dir: pos.normalize_or(DVec3::Y).as_vec3().as_dvec3().to_array(),
        radius: DIG_RADIUS,
        depth: BITE.0,
    };
    digs.push(stamp);
    dug.write(TerrainDug(stamp));
}

/// Takes one bite of the ground at planet position `pos` of `body`, seen at `at` in render space
/// with the local up `up`: carves or stamps it, spills its stone beside it and throws clods, unless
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
    let carved = vox.map_or(Ok(false), |vox| {
        tunnel(globe, (body, pos, BITE.0), hit.deep, vox, digs)
    });
    match carved {
        Err(why) => return Err(worn_words(why)),
        Ok(false) => stamp(body, pos, digs, dug),
        Ok(true) => {}
    }
    if hit.mineral != Mineral::Ice {
        let stack = super::ore(hit.mineral, BITE.1);
        spills.write(Spill { at, stack });
        flings.write_batch(dig_clods(hit.mineral, at, up));
    }
    Ok(hit.mineral)
}
