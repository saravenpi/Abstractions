//! The flight of a spent casing: thrown from the port, it falls, bounces off the ground, slides,
//! comes to rest and lies until its life is over. Nothing here reads the world.

use bevy::prelude::*;

use super::super::tune::{CASING_BOUNCE, CASING_GRIP, CASING_LIFE, CASING_SETTLE, CASING_THROW};
use crate::condition::luck;

/// One pooled casing.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Casing {
    /// True while it flies or lies.
    pub live: bool,
    /// Velocity in render space, in metres per second.
    pub velocity: Vec3,
    /// Spin about its axis and across it, in radians per second.
    pub spin: Vec3,
    /// Seconds since it was thrown.
    pub age: f32,
    /// True once it came to rest on the ground.
    pub settled: bool,
}

/// Returns where a casing of a shot from `muzzle` along `way` leaves a port `back` metres behind
/// the muzzle, with `up` the local up, and the casing that flies from there: thrown to the right,
/// up and a little back, spinning, varied by `seed`.
pub fn thrown((muzzle, way, up): (Vec3, Vec3, Vec3), back: f32, seed: u32) -> (Vec3, Casing) {
    let right = way.cross(up).normalize_or(Vec3::X);
    let jitter = 0.8 + 0.4 * luck(seed);
    let [side, lift, rear] = CASING_THROW;
    let velocity = (right * side + up * lift - way * rear) * jitter;
    let spin = Vec3::new(18.0 * jitter, 4.0, 30.0 * (luck(seed ^ 0x2b) - 0.5));
    let casing = Casing {
        live: true,
        velocity,
        spin,
        age: 0.0,
        settled: false,
    };
    (muzzle - way * back, casing)
}

/// Bounces `casing` off the ground of unit `up` it just touched: it keeps [`CASING_BOUNCE`] of its
/// speed into the ground, turned out, and [`CASING_GRIP`] of the rest and of its spin, and rests
/// once slower than [`CASING_SETTLE`].
fn touch(casing: &mut Casing, up: Vec3) {
    let into = casing.velocity.dot(up);
    let along = casing.velocity - up * into;
    casing.velocity = along * CASING_GRIP - up * into.min(0.0) * CASING_BOUNCE;
    casing.spin *= CASING_GRIP;
    if casing.velocity.length() < CASING_SETTLE {
        casing.velocity = Vec3::ZERO;
        casing.spin = Vec3::ZERO;
        casing.settled = true;
    }
}

/// Moves `casing` at `place` one step of `dt` seconds under `gravity`, over ground of unit `up`
/// that lies `clearance` metres under it, and bounces it off that ground when it reaches it. A
/// casing at rest only ages.
pub fn step(
    casing: &mut Casing,
    place: &mut Transform,
    (up, gravity, clearance): (Vec3, Vec3, f32),
    dt: f32,
) {
    casing.age += dt;
    if casing.settled {
        return;
    }
    casing.velocity += gravity * dt;
    let moved = casing.velocity * dt;
    place.translation += moved;
    place.rotate(Quat::from_scaled_axis(casing.spin * dt));
    let gap = clearance + moved.dot(up);
    if gap < 0.0 {
        place.translation -= up * gap;
        touch(casing, up);
    }
}

/// Returns true when `casing` has lived its [`CASING_LIFE`] and is let go.
pub fn spent(casing: &Casing) -> bool {
    casing.age >= CASING_LIFE
}

/// Returns the slot a new casing takes: a free one, else the one thrown longest ago. `ages` holds
/// the age of each slot, or nothing for a free one.
pub fn oldest(ages: impl Iterator<Item = Option<f32>>) -> usize {
    let mut best = (0, f32::NEG_INFINITY);
    for (slot, age) in ages.enumerate() {
        let score = age.unwrap_or(f32::INFINITY);
        if score > best.1 {
            best = (slot, score);
        }
    }
    best.0
}
