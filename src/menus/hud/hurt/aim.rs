//! Where a blow came from, as the screen shows it: the bearing of its source around the robot,
//! counted from the way the camera looks, and the point of the screen edge it points at.

use bevy::prelude::*;

/// Returns the way from the contact point `at` to where the blow came from: toward the attacker
/// at `by` when its place is known and apart from the contact, else out of the struck surface
/// along `normal`.
pub fn source(at: Vec3, normal: Vec3, by: Option<Vec3>) -> Vec3 {
    by.map(|from| from - at)
        .filter(|way| way.length_squared() > 1e-4)
        .unwrap_or(normal)
}

/// Returns the bearing of `way` around `up`, in radians from the way the camera looks: 0 ahead,
/// a quarter turn positive to the right, a half turn behind and a quarter turn negative to the
/// left. A camera looking straight along `up` counts from the top of its view, `top`.
pub fn bearing(way: Vec3, (forward, top): (Vec3, Vec3), up: Vec3) -> f32 {
    let flat = |v: Vec3| v - up * v.dot(up);
    let level = flat(forward);
    let chosen = [flat(top), level][usize::from(level.length_squared() > 1e-6)];
    let ahead = chosen.normalize_or_zero();
    let right = ahead.cross(up);
    let way = flat(way);
    way.dot(right).atan2(way.dot(ahead))
}

/// Returns the point of the screen edge a blow at `bearing` points at, as the anchor of a node
/// that covers the screen: from -0.5 to 0.5 across and down, the top for a blow ahead and the
/// bottom for one behind. `aspect` is the width of the screen over its height, so the angle on
/// screen is the bearing.
pub fn edge(bearing: f32, aspect: f32) -> Vec2 {
    let aspect = aspect.max(1e-3);
    let way = Vec2::new(bearing.sin() / aspect, -bearing.cos());
    let reach = way.x.abs().max(way.y.abs()).max(1e-6);
    way * (0.5 / reach)
}

/// Returns whether the point `anchor` of [`edge`] lies on the top or the bottom edge rather than
/// on a side, so an arc there stretches across the screen.
pub fn across(anchor: Vec2) -> bool {
    anchor.y.abs() >= anchor.x.abs()
}
