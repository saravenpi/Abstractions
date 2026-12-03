//! Shared setups of the tests of the area hit shapes and of the ground the moves need: open and flat
//! ground, a robot standing on it, a body of the test zoo at rest and a chamber of a cave.

use bevy::math::{Quat, Vec2, Vec3};

use super::area::Ground;
use super::fight::moves::rig::{body, zoo};
use super::touch::{Rod, standing};
use crate::fauna::cave::CaveBound;
use crate::life::body::{Body, frames};
use crate::player::{BODY_LENGTH, BODY_RADIUS};

/// Gravity of the tests, in metres per second squared.
pub const G: f32 = 9.8;

/// Returns open ground: nothing stands anywhere.
pub fn open(_: Vec2) -> f32 {
    f32::INFINITY
}

/// Returns flat ground at 0.
pub fn flat(_: Vec2) -> f32 {
    0.0
}

/// Returns the ground of heights `height`, free metres `free` and chamber `cave`.
pub fn on<'a>(
    height: &'a dyn Fn(Vec2) -> f32,
    free: &'a dyn Fn(Vec2) -> f32,
    cave: Option<&'a CaveBound>,
) -> Ground<'a> {
    Ground { height, free, cave }
}

/// Returns the hurtbox of a robot standing with its soles at `(x, y, z)`.
pub fn robot(x: f32, y: f32, z: f32) -> [Rod; 1] {
    [standing(Vec3::new(
        x,
        y + 0.5 * BODY_LENGTH + BODY_RADIUS,
        z,
    ))]
}

/// Returns the body of the test body `name` and where its parts rest.
pub fn drawn(name: &str) -> (Body, Vec<(Vec3, Quat)>) {
    let found = zoo().into_iter().find(|(n, _)| *n == name);
    let body = body(&found.expect("a test body").1);
    let rest = frames(&body.parts);
    (body, rest)
}

/// Returns a flat chamber of 20 m radius around the origin, `height` metres high.
pub fn chamber(height: f32) -> CaveBound {
    CaveBound {
        floor_y: 0.0,
        tilt: Vec2::ZERO,
        center: Vec2::ZERO,
        radius: 20.0,
        height,
    }
}
