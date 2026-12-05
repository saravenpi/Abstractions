//! Whether the ground at a mouth holds a cave worth entering: a tunnel under thin ground stops at its
//! first rings, and what is left is a hole with a roof too low to stand under, no cave.

use super::layout::{chamber, tunnel};
use super::plan::CavePortal;
use super::shape::Shape;
use crate::world::Terrain;

/// Fewest rings of the main spine of a cave: the first ring past the mouth, and two more for a room
/// to stand in. A count of rings.
pub(super) const MIN_RINGS: usize = 3;

/// Returns true when the tunnel and the chamber of `portal`, laid out in `view`, the metric view around
/// its entrance, reach [`MIN_RINGS`] rings before the ground over them grows too thin.
pub(super) fn roomy(view: &Terrain, portal: &CavePortal) -> bool {
    let shape = Shape::of(portal.kind);
    let mut spine = Vec::with_capacity(shape.steps + 7);
    let yaw = tunnel(view, portal, &shape, &mut spine);
    chamber(view, portal, &shape, (yaw, &mut spine));
    spine.len() >= MIN_RINGS
}
