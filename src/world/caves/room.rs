//! Whether the ground at a mouth holds a cave worth entering: a tunnel under thin ground stops at its
//! first rings, and what is left is a hole with a roof too low to stand under, no cave. And whether
//! the robot can walk up to it.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::layout::{chamber, tunnel};
use super::plan::CavePortal;
use super::shape::Shape;
use super::tune::{APPROACH, CUT_REACH};
use crate::space::footing::WALKABLE;
use crate::world::Terrain;

/// Fewest rings of the main spine of a cave: the first ring past the mouth, and two more for a room
/// to stand in. A count of rings.
pub(super) const MIN_RINGS: usize = 3;

/// Metres of ground read past the cells a hole cuts, one a metre, on the way up to the back of a mouth.
const WAY_UP: usize = 6;

/// Returns true when the tunnel and the chamber of `portal`, laid out in `view`, the metric view around
/// its entrance, reach [`MIN_RINGS`] rings before the ground over them grows too thin.
pub(super) fn roomy(view: &Terrain, portal: &CavePortal) -> bool {
    let shape = Shape::of(portal.kind);
    let mut spine = Vec::with_capacity(shape.steps + 7);
    let yaw = tunnel(view, portal, &shape, &mut spine);
    chamber(view, portal, &shape, (yaw, &mut spine));
    spine.len() >= MIN_RINGS
}

/// Returns the steepest rise over run the ground of a mouth and of the way up to it may have: a share
/// [`APPROACH`] of the steepest the robot walks up, see [`WALKABLE`].
pub(super) fn steep() -> f32 {
    APPROACH * (1.0 - WALKABLE * WALKABLE).sqrt() / WALKABLE
}

/// Returns true when the ground of `view` the robot walks over up to the back of the hole of
/// `portal`, the way in heading `yaw`, rises or falls no faster than [`steep`] from one metre to the
/// next, from the cells the hole cuts out to [`WAY_UP`] metres further.
pub(super) fn way_up(view: &Terrain, portal: &CavePortal, yaw: f32) -> bool {
    let (back, out) = (Vec2::from_angle(yaw + PI), portal.hole() + CUT_REACH);
    let ground = |k: usize| {
        let at = portal.entry_xz + back * (out + k as f32);
        view.height(at.x, at.y)
    };
    let path: Vec<f32> = (0..=WAY_UP).map(ground).collect();
    path.windows(2)
        .all(|pair| (pair[1] - pair[0]).abs() <= steep())
}
