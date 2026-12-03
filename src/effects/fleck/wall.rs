//! Flecks and the habitat of the base: a fleck thrown inside lands on its floor, not on the ground
//! under it, and a fleck that flies into one of its walls, its roof or its floor stops there. A drop,
//! a speck or a spark ends on the wall; a chunk loses the part of its speed that went into it and
//! falls along it, and rests where it meets the floor. The test is a short move against two boxes,
//! read only when the base stands on the planet of the anchor, and skipped at once for a fleck far
//! from the house: no physics ray, and nothing at all away from the base.

use bevy::prelude::*;

use super::pool::Fleck;
use super::rest::Kind;
use crate::home::{Base, Door, Walls};
use crate::space::Anchor;

/// Returns the habitat in render space when the base stands on the planet the `anchor` is on.
pub fn house(anchor: Option<&Anchor>, base: Option<&Base>, door: Option<&Door>) -> Option<Walls> {
    base?.walls(anchor?, door)
}

/// Gives `fleck`, thrown from `from`, the floor of the habitat as its ground when it starts inside.
pub fn floor(fleck: &mut Fleck, from: Vec3, walls: Option<&Walls>) {
    let Some(walls) = walls.filter(|walls| walls.inside(from)) else {
        return;
    };
    let (point, up) = walls.floor();
    fleck.plane = Some((point - from, up));
}

/// Stops `fleck`, which moved from `from` to where `place` stands, at the first face of the habitat
/// the move met, out of it by its radius. Returns false when it ended there: a drop, a speck or a
/// spark. A chunk keeps the speed along the face, and rests once the face is a floor.
pub fn stop(fleck: &mut Fleck, place: &mut Transform, from: Vec3, walls: Option<&Walls>) -> bool {
    let Some(walls) = walls else {
        return true;
    };
    let Some((hit, normal)) = walls.stop(from, place.translation) else {
        return true;
    };
    let at = hit + normal * fleck.radius.max(0.01);
    fleck.plane = fleck
        .plane
        .map(|(way, up)| (way - (at - place.translation), up));
    place.translation = at;
    if fleck.kind != Kind::Chunk {
        return false;
    }
    fleck.velocity -= normal * fleck.velocity.dot(normal).min(0.0);
    if normal.dot(walls.turn * Vec3::Y) > 0.7 {
        fleck.velocity = Vec3::ZERO;
        fleck.rest = fleck.rest.or(Some(0.0));
    }
    true
}
