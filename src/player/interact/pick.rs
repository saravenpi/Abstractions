//! The pick of the aim, with no world: where a ray enters the box of a thing, and which of the
//! things it passes through the robot would use.

use bevy::math::Affine3A;
use bevy::prelude::*;

use super::tune::{BEHIND, EDGE, THINNEST};

/// The first solid the aim ray meets: its entity and how far along the ray, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    /// The entity of the collider met.
    pub entity: Entity,
    /// Distance along the ray, in metres.
    pub at: f32,
}

/// A thing the aim ray passes through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sighted {
    /// The thing.
    pub entity: Entity,
    /// Distance along the ray where it enters the thing, in metres.
    pub enter: f32,
    /// How far from the robot the thing may be used, in metres.
    pub reach: f32,
}

/// Returns the span of the ray left in `(near, far)` once cut by one slab of the box: the ray
/// starts at `start` and moves by `way` per metre on this axis, the slab is `half` on each side.
fn slab((near, far): (f32, f32), start: f32, way: f32, half: f32) -> Option<(f32, f32)> {
    if way.abs() < 1e-9 {
        return (start.abs() <= half).then_some((near, far));
    }
    let (a, b) = ((-half - start) / way, (half - start) / way);
    let (lo, hi) = (a.min(b).max(near), a.max(b).min(far));
    (lo <= hi).then_some((lo, hi))
}

/// Returns how far along the ray from `from` along the unit `dir` it enters the box of half sides
/// `half` around `centre`, both in the frame `pose`, or nothing when it misses the box or the box is
/// behind. A ray that starts inside the box enters it at once. No side is thinner than
/// [`THINNEST`].
pub fn enters(
    pose: &Affine3A,
    (centre, half): (Vec3, Vec3),
    (from, dir): (Vec3, Vec3),
) -> Option<f32> {
    let back = pose.inverse();
    let start = back.transform_point3(from) - centre;
    let way = back.transform_vector3(dir);
    let half = half.max(Vec3::splat(THINNEST));
    let mut span = (0.0, f32::INFINITY);
    for axis in 0..3 {
        span = slab(span, start[axis], way[axis], half[axis])?;
    }
    Some(span.0)
}

/// Returns true when `seen` is in sight past `wall`: it is the wall, or it enters the ray before
/// the wall, give or take [`EDGE`].
fn clear(seen: &Sighted, wall: Option<Wall>) -> bool {
    wall.is_none_or(|wall| wall.entity == seen.entity || seen.enter <= wall.at + EDGE)
}

/// Returns the thing the robot at `robot` would use among the things the ray from `from` along the
/// unit `dir` passes through: of those in sight past the first `wall`, ahead of the robot, and
/// within their reach of it where the ray enters them, the one the ray enters first.
pub fn nearest(
    seen: impl IntoIterator<Item = Sighted>,
    (from, dir): (Vec3, Vec3),
    robot: Vec3,
    wall: Option<Wall>,
) -> Option<Entity> {
    let usable = |seen: &Sighted| {
        let point = from + dir * seen.enter;
        let ahead = (point - robot).dot(dir) >= -BEHIND;
        ahead && point.distance(robot) <= seen.reach && clear(seen, wall)
    };
    seen.into_iter()
        .filter(usable)
        .min_by(|a, b| a.enter.total_cmp(&b.enter))
        .map(|seen| seen.entity)
}
