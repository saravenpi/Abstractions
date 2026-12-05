//! What no dig opens: the rock around a cave and the ground of its mouth. The dug ground knows only
//! the height field, so a dig that reached a cave would show its shell from behind and leave its
//! collider standing in the hole, and a dug region drawn over a mouth would close it with the ground
//! the mouth cut away.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::plan::{CavePlan, SpineNode, caves_near, portals_near};
use super::shelter::{BULGE, REACH};
use super::tune::{CARVE_SPAN, CUT_REACH, KEEP_MOUTH, KEEP_ROCK, KEEP_TALL, PLUG_SCAN};
use crate::world::Terrain;
use crate::world::mesh::Frame;
use crate::world::vox::tune::{BRICK, CELL};

/// Returns true when frame position `p` lies within [`KEEP_ROCK`] metres of the wall of the tube
/// between spine nodes `a` and `b`, or inside it: the tube is as wide and as tall as its rings, so the
/// ground over a low wide chamber is kept no higher than over its roof.
fn by_tube(a: SpineNode, b: SpineNode, p: Vec3) -> bool {
    let along = b.pos - a.pos;
    let t = ((p - a.pos).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
    let off = p - (a.pos + along * t);
    let half = |from: f32, to: f32| (from + (to - from) * t) * BULGE + KEEP_ROCK;
    let flat = off.xz().length() / half(a.rx, b.rx);
    let tall = off.y / half(a.ry, b.ry);
    flat * flat + tall * tall <= 1.0
}

/// Returns true when a dig that strikes `p`, in the frame of the cave of `plan`, is one the cave
/// keeps out: within [`KEEP_MOUTH`] metres of the hole of its mouth and [`KEEP_TALL`] metres of its
/// height, where its stones stand and its wall is joined to the ground, or within [`KEEP_ROCK`]
/// metres of the rock of its tunnel, its chamber or an alcove.
pub(super) fn held(plan: &CavePlan, p: Vec3) -> bool {
    let level = (p.y - plan.entry_y).abs() < KEEP_TALL;
    let mouth = level && p.xz().length() < plan.hole() + KEEP_MOUTH;
    let alcoves = plan.alcoves.iter().map(|alcove| alcove.spine.as_slice());
    let mut spines = alcoves.chain([plan.main_spine.as_slice()]);
    mouth || spines.any(|spine| spine.windows(2).any(|pair| by_tube(pair[0], pair[1], p)))
}

/// Returns true when a dig that strikes planet position `pos` would open a cave of `terrain` or
/// lower the ground its mouth stands in, whether its shell is streamed in or not: no dig is made
/// there, see [`held`].
pub fn keeps(terrain: &Terrain, pos: DVec3) -> bool {
    if !terrain.globe().has_ground() {
        return false;
    }
    let chart = terrain.locate(pos);
    let near = caves_near(terrain, Vec2::new(chart.x, chart.z), REACH);
    near.iter()
        .any(|plan| held(plan, Frame::at(terrain, plan.entry_xz).local(pos)))
}

/// Returns true when a carve that strikes planet position `pos` would have a dug region draw its
/// ground over the mouth of a cave of `terrain`. A region draws whole brick columns, 8 m wide: those
/// within [`CARVE_SPAN`] metres of the carve and one more around them. Such a column that holds a
/// cell the mouth cuts would draw the ground of the height field there, and plug the mouth.
pub fn plugs(terrain: &Terrain, pos: DVec3) -> bool {
    let chart = terrain.locate(pos);
    let at = Vec2::new(chart.x, chart.z);
    let column = BRICK as f32 * CELL;
    let span = Vec2::splat(CARVE_SPAN);
    let low = (((at - span) / column).floor() - Vec2::ONE) * column;
    let high = (((at + span) / column).floor() + Vec2::splat(2.0)) * column;
    let portals = portals_near(terrain, at, PLUG_SCAN);
    portals.iter().any(|portal| {
        let nearest = portal.entry_xz.clamp(low, high);
        nearest.distance(portal.entry_xz) < portal.hole() + CUT_REACH
    })
}
