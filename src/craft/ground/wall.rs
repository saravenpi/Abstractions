//! The room ahead of the robot: how far a thing put down may go before a wall, so it never lies
//! inside a rock, a tree, a hill or the hull of a ship.

use avian3d::prelude::*;
use bevy::prelude::*;

/// Returns how far along `way` from `from` the middle of a thing `half` metres across may go, at
/// most `far`: `half` short of the first solid `open` lets the ray meet, and never behind `from`.
pub(super) fn room(
    space: &SpatialQuery,
    (from, way): (Vec3, Dir3),
    (far, half): (f32, f32),
    open: &dyn Fn(Entity) -> bool,
) -> f32 {
    let filter = SpatialQueryFilter::default();
    let hit = space.cast_ray_predicate(from, way, far + half, true, &filter, open);
    hit.map_or(far, |hit| (hit.distance - half).clamp(0.0, far))
}
