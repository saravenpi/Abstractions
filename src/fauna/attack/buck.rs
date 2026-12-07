//! The buck of a slam or a rear: a robot that rides the back of the body, its soles over the hips and
//! within the footprint (see `super::fight::brain::zone`), is thrown off as the body comes down. A
//! robot standing on the hide is struck; one that jumped clear of it, by more than [`RIDE_CLEAR`], or
//! off it, is not. The answer to a rider's buck is to jump as the body heaves up.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::area::{Ground, body};
use super::fight::brain::zone::{Zone, zone};
use super::kit::tune::RIDE_CLEAR;
use super::span::Drawn;
use super::touch::Rod;
use crate::life::body::PartKind;

/// Returns the metres over the ground under its root the top of the torso of `drawn` lies at rest.
pub fn top(drawn: &Drawn) -> f32 {
    let torso = |p: &crate::life::body::Part| p.kind == PartKind::Torso;
    drawn.most(torso, |r| r.radius + r.from.y.max(r.to.y))
}

/// Returns true when the body `drawn`, its root at `root` facing the flat unit way `facing`, bucks off
/// a robot of hurtboxes `hurt` on `ground`: the robot rides its back and its soles are on the hide.
pub fn bucks(ground: &Ground, drawn: &Drawn, (root, facing): (Vec3, Vec2), hurt: &[Rod]) -> bool {
    let (_, soles) = body(hurt);
    let rise = soles.y - (ground.height)(root.xz());
    let gap = (soles - root).xz();
    zone(drawn, (gap, facing), rise) == Zone::Back
        && rise <= top(drawn).max(drawn.body.height) + RIDE_CLEAR
}
