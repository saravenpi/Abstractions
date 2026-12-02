//! The pure rules of a body on a hull, in the upright frame of the body: what the wind and the
//! motion of the hull push it with, and how much of that its soles hold. What the hull carries
//! it at is `space::Deck::velocity_at`.

use bevy::prelude::*;

use super::tune::{DRAG_AREA, GRIP, SOLE_CLAMP};
use crate::gear::tune::BODY_MASS;

/// Returns the acceleration in metres per second squared the air gives a standing body it
/// passes at `wind` metres per second, the air weighing `density` kilograms per cubic metre:
/// the dynamic pressure times the drag area over the mass, along the wind. None in vacuum.
pub fn blown(density: f32, wind: Vec3) -> Vec3 {
    wind * (0.5 * density.max(0.0) * DRAG_AREA / BODY_MASS * wind.length())
}

/// Returns the acceleration a body would take against a hull that accelerates at `hull` if
/// nothing held it, the air pushing it with `blown`: it stays behind a hull that speeds up.
pub fn push(hull: Vec3, blown: Vec3) -> Vec3 {
    blown - hull
}

/// Returns the largest acceleration in metres per second squared the soles give a body along a
/// deck of normal `normal`: [`GRIP`] times what presses it on the deck, which is its weight
/// under `gravity`, the magnets of the soles, and the push of the deck against it, less what
/// `push` lifts it with. Zero when nothing presses it on: the hull dropped away from under it.
///
/// The pull of the weight down a tilted deck is left out, as on any slope the walker stands on:
/// a deck too steep to stand on is the footing rule of the walker, not this one.
pub fn grip(normal: Vec3, gravity: f32, push: Vec3) -> f32 {
    let pressed = gravity.max(0.0) * normal.y.max(0.0) + SOLE_CLAMP - push.dot(normal);
    GRIP * pressed.max(0.0)
}

/// Returns the velocity along the deck of a body after `dt` seconds: `free` is the one it would
/// have with no friction, `asked` the one its legs go for, and the soles move it from the first
/// toward the second by no more than `grip` metres per second squared allows. A body at rest
/// that is pushed less than the grip stays at rest; pushed more, it slides.
pub fn traction(free: Vec3, asked: Vec3, grip: f32, dt: f32) -> Vec3 {
    free + (asked - free).clamp_length_max(grip.max(0.0) * dt)
}
