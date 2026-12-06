//! Where the robot is around the body of an animal that fights it: in front, on a flank, behind, under
//! the belly or between the legs, or up on its back. The pick of a move scores each move by the zones
//! it strikes (see `super::shape`), and the largest animal moves its body when nothing it has strikes
//! the zone the robot is in.

use bevy::math::Vec2;

use super::super::super::span::Drawn;
use super::super::moves::fits::top;
use super::tune::{BACK_RISE, BEHIND, FRONT};
use crate::player::BODY_RADIUS;

/// Where the robot is around a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Zone {
    /// Ahead of the body, outside its footprint.
    Front,
    /// Beside it.
    Side,
    /// Behind its shoulders.
    Behind,
    /// On the ground within its footprint: under the belly or between the legs.
    Under,
    /// Within its footprint and high up: on its back.
    Back,
}

impl Zone {
    /// Returns the bit of the zone in a set of zones.
    pub const fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// Returns the zone of a robot `gap` metres off along the ground and `rise` metres over the ground
/// under the root of the body `drawn`, which faces the flat unit way `facing`. Within the footprint
/// of the body, from its rump to its nose and as wide as its girth, the robot is under it, or on its
/// back once it stands past [`BACK_RISE`] of the top of the body. Outside it the angle off the way it
/// faces sorts front, flank and behind.
pub fn zone(drawn: &Drawn, (gap, facing): (Vec2, Vec2), rise: f32) -> Zone {
    let (fore, aft, girth) = (drawn.fore(), drawn.aft(), drawn.spine().2);
    let along = gap.dot(facing);
    let across = gap.perp_dot(facing).abs();
    let inside = along <= fore && along >= -aft && across <= girth + BODY_RADIUS;
    let cos = facing.dot(gap.normalize_or_zero());
    match (inside, rise > BACK_RISE * top(drawn)) {
        (true, true) => Zone::Back,
        (true, false) => Zone::Under,
        _ if cos > FRONT => Zone::Front,
        _ if cos < BEHIND => Zone::Behind,
        _ => Zone::Side,
    }
}
