//! Whether the terrain hides the reflection of an actor: the light goes from a point `p` of the
//! actor to a point `w` of the water, then to the eye. The main depth already hides water behind
//! the terrain, the leg from `w` to the eye; this checks the leg from `p` to `w`, which the
//! mirror camera cannot, since it does not draw the terrain.

use bevy::prelude::*;

use super::plane::Plane;
use super::tune::{SLACK, STEPS};

/// Returns where the eye at `eye` sees the reflection of `p` on the water `plane`: where the line
/// from the eye to `p` mirrored about the water crosses it. Nothing when the eye or `p` is not above
/// the water: no light of `p` reaches the eye through the water.
pub fn bounce(plane: &Plane, eye: Vec3, p: Vec3) -> Option<Vec3> {
    let (high, low) = (plane.height(eye), plane.height(p));
    if high <= 0.0 || low <= 0.0 {
        return None;
    }
    Some(eye.lerp(plane.mirror(p), high / (high + low)))
}

/// Returns whether the ground rises over the path of the light from `p` to the water at `w`, by
/// more than [`SLACK`] at any of [`STEPS`] samples, `p` included and `w` left out. `above` gives
/// the height in metres of a point above the ground, negative under it.
pub fn blocked(p: Vec3, w: Vec3, above: impl Fn(Vec3) -> f32) -> bool {
    (0..STEPS).any(|step| above(p.lerp(w, step as f32 / STEPS as f32)) < -SLACK)
}

/// Returns whether the terrain hides from the eye at `eye` the reflection on `plane` of every one
/// of the `points` of an actor, the ground given by `above` as in [`blocked`]. One clear point
/// shows the actor whole.
pub fn hidden(
    plane: &Plane,
    eye: Vec3,
    points: impl IntoIterator<Item = Vec3>,
    above: impl Fn(Vec3) -> f32,
) -> bool {
    points
        .into_iter()
        .all(|p| bounce(plane, eye, p).is_none_or(|w| blocked(p, w, &above)))
}
