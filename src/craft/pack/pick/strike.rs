//! What a blow on the ground strikes: how deep the face lies under the ground the planet gave, and
//! the stone a dig there gives. The crack, the dig and the prompt all read it here, so the blows a
//! face takes, the refusal of the pick, the heap that falls and the words of the prompt agree.
//!
//! A face of bare stone is read where it is struck: the vein the robot sees on a wall is the vein
//! it breaks. A face still under soil is read where the dig reaches, under the soil.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::tune::SOIL_DEPTH;
use super::tunnel::sunk;
use crate::craft::matter::Mineral;
use crate::craft::pack::mineral_name;
use crate::space::{Anchor, Location};
use crate::universe::{BodyId, PlanetRecord};
use crate::world::digs::Digs;
use crate::world::rocks::vein_mineral;
use crate::world::vox::tune::START_DEPTH;
use crate::world::vox::{Vox, locate};
use crate::world::{Globe, Terrain};

/// Depth of a crater from which the ground counts as dug, in metres: a shallower scrape reads as
/// untouched ground.
const SCRAPE: f32 = 0.05;

/// A face of the ground as a blow meets it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Struck {
    /// Metres the face lies under the ground the planet gave: the depth the gate of the pick judges.
    pub deep: f32,
    /// True when the ground was dug there: a crater, or a tunnel under the ground.
    pub opened: bool,
    /// The stone a dig there gives.
    pub mineral: Mineral,
    /// True when that stone is a vein, false for the host stone between the veins.
    pub vein: bool,
}

/// What the face under the crosshair is read from: the dig marks, the world, where the robot is,
/// the anchor of render space and the carved regions, each missing while no world is loaded.
pub(crate) type Below<'w> = (
    Option<Res<'w, Digs>>,
    Option<Res<'w, Terrain>>,
    Option<Res<'w, Location>>,
    Option<Res<'w, Anchor>>,
    Option<Res<'w, Vox>>,
);

/// Returns the stone the ground of the planet of `record` gives between its veins: the first stone
/// that lies on its surface, basalt where none does.
pub fn host(record: &PlanetRecord) -> Mineral {
    let lying = Mineral::SURFACE.into_iter().find(|m| m.lies_on(record));
    lying.unwrap_or(Mineral::Basalt)
}

/// Returns how far under a face `deep` metres down the stone of a dig that reaches `reach` metres
/// is read, in metres: at the face itself once it is bare stone, under the soil while soil covers it.
pub fn under(deep: f32, reach: f32) -> f32 {
    if deep < SOIL_DEPTH { reach } else { 0.0 }
}

/// Returns what a blow at planet position `pos` of `body` strikes on `globe`, for a dig that reaches
/// `reach` metres: the depth of the face under the craters of `digs` and under the ground, and the
/// stone the dig gives there.
pub fn struck(globe: &Globe, digs: &Digs, (body, pos): (BodyId, DVec3), reach: f32) -> Struck {
    let dir = pos.normalize_or(DVec3::Y);
    let crater = digs.depth_at(body, dir, globe.radius());
    let buried = sunk(globe, pos);
    let deep = crater.max(buried);
    let below = under(deep, reach);
    let at = pos - dir * f64::from(below);
    let vein = vein_mineral(globe.record(), globe.seed(), at, deep + below);
    Struck {
        deep,
        opened: crater >= SCRAPE || buried > START_DEPTH,
        mineral: vein.unwrap_or_else(|| host(globe.record())),
        vein: vein.is_some(),
    }
}

/// Returns `hit`, read at planet position `pos` of `body` on `globe`, as dug when a region of `vox`
/// holds that ground and its face lies a scrape or more under the ground the planet gave: a pit
/// carved there, however shallow, is dug ground.
pub fn carved(hit: Struck, (globe, vox): (&Globe, &Vox), (body, pos): (BodyId, DVec3)) -> Struck {
    let (key, local) = locate(pos, (globe.leaf_level(), globe.radius()));
    let held = vox.covers(body, key, local.floor().as_ivec3());
    Struck {
        opened: hit.opened || (held && hit.deep >= SCRAPE),
        ..hit
    }
}

/// Returns what the prompt names a dig of the face `hit` by, and how deep it says the face lies, in
/// centimetres: the stone of a vein laid bare, "ground" for soil, host stone and ground nobody dug,
/// whose depth is none.
pub fn told(hit: &Struck) -> (&'static str, u32) {
    if !hit.opened {
        return ("ground", 0);
    }
    let bare = hit.vein && hit.deep >= SOIL_DEPTH;
    let thing = if bare {
        mineral_name(hit.mineral)
    } else {
        "ground"
    };
    (thing, (hit.deep.max(0.0) * 100.0).round() as u32)
}

/// Returns what the prompt names the ground at `at`, a point in render space, by and how deep it is
/// dug, in centimetres, for a dig that reaches `reach` metres: a pit carved in a region counts as
/// dug however shallow. "ground" and no depth while no world is loaded.
pub(crate) fn named(
    at: Vec3,
    (digs, terrain, location, anchor, vox): &Below,
    reach: f32,
) -> (&'static str, Option<u32>) {
    let world = digs.as_ref().zip(terrain.as_ref());
    let place = location.as_ref().zip(anchor.as_ref());
    let Some(((digs, terrain), (location, anchor))) = world.zip(place) else {
        return ("ground", None);
    };
    let pos = anchor.to_frame(at);
    let globe: &Globe = terrain.globe();
    let body = location.body;
    let hit = struck(globe, digs, (body, pos), reach);
    let hit = match vox {
        Some(vox) => carved(hit, (globe, &**vox), (body, pos)),
        None => hit,
    };
    let (thing, down) = told(&hit);
    (thing, Some(down))
}
