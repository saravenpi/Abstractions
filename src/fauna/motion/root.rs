//! The root of a body: its velocity on a spring, its heading, and how it is placed over the ground.

use std::f32::consts::{PI, TAU};

use bevy::math::{Quat, Vec2, Vec3};

use super::rig::{Drive, Motion};
use super::spring::Spring;
use crate::life::body::Body;

/// Speed in metres per second under which a body keeps its heading.
const STILL: f32 = 0.03;

/// Times the natural frequency of its root at which a body standing on its feet pivots toward what
/// it faces: a step turn, about one stride angle per stride, twice as quick as the heading it turns
/// to while it walks.
const PIVOT: f32 = 2.5;

/// Least damping of the pivot of a standing body: it settles on what it faces without swinging past.
const PIVOT_DAMP: f32 = 0.75;

/// Returns `angle` brought within half a turn of 0.
pub fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// Returns the yaw of `dir` about +Y, 0 for -Z.
pub fn yaw_of(dir: Vec3) -> f32 {
    (-dir.x).atan2(-dir.z)
}

/// Moves the root of `m` by `dt` seconds toward the velocity `drive` asks, kept level if `flat`,
/// turns its heading into its way and returns its velocity. A body that stands and faces something
/// pivots on its planted feet toward it at [`PIVOT`] times its own frequency, so an animal winding up
/// keeps facing a robot that steps aside until its attack commits.
pub fn travel(m: &mut Motion, drive: &Drive, flat: bool, dt: f32) -> Vec3 {
    let want = if flat {
        drive.velocity.with_y(0.0)
    } else {
        drive.velocity
    };
    let vel = m.root.vel.step(&m.tune.root(), want, dt);
    m.root.at += vel * dt;
    let now = m.root.yaw.at;
    let facing = drive
        .look
        .map(|at| (at - m.root.at).with_y(0.0))
        .filter(|gap| drive.excite > 0.0 && gap.length() > STILL);
    let moving = vel.with_y(0.0).length() > STILL;
    let goal = match (moving, facing) {
        (true, _) => now + wrap(yaw_of(vel) - now),
        (false, Some(gap)) => now + wrap(yaw_of(gap) - now),
        (false, None) => now,
    };
    let spring = match (moving, facing) {
        (false, Some(_)) => Spring::new(PIVOT * m.tune.f, m.tune.zeta.max(PIVOT_DAMP), 0.0),
        _ => m.tune.heading(),
    };
    m.root.yaw.step(&spring, goal, dt);
    vel
}

/// Carries the hold of `m` with the ground under its root, puts the root on that ground and returns
/// its height: the held height moves by as much as the ground under the root moved since the last
/// step, so the spring that holds the body lags only on what its feet add to the ground, never on the
/// slope or the bump it crosses, at any speed. Ground that dropped by more than `edge` metres is an
/// edge: the hold stays where it was, and the body falls from there.
pub fn ride(m: &mut Motion, ground: &dyn Fn(Vec2) -> f32, edge: f32) -> f32 {
    let base = ground(Vec2::new(m.root.at.x, m.root.at.z));
    let moved = base - m.root.floor;
    if moved > -edge {
        m.root.hold.shift(Vec3::X * moved);
    }
    m.root.floor = base;
    m.root.at.y = base;
    base
}

/// Returns the heading of `m` as a rotation about +Y.
pub fn heading(m: &Motion) -> Quat {
    Quat::from_rotation_y(m.root.yaw.at)
}

/// Returns the height of `ground` under `at`, and the pitch and roll of the ground there seen
/// from a heading `yaw`, sampled `reach` metres around it.
pub fn slope(ground: &dyn Fn(Vec2) -> f32, at: Vec3, yaw: Quat, reach: f32) -> Vec3 {
    let height = |offset: Vec3| {
        let p = at + yaw * offset;
        ground(Vec2::new(p.x, p.z))
    };
    let (front, back) = (height(Vec3::NEG_Z * reach), height(Vec3::Z * reach));
    let (right, left) = (height(Vec3::X * reach), height(Vec3::NEG_X * reach));
    let span = 2.0 * reach.max(1e-3);
    let middle = 0.25 * (front + back + right + left);
    Vec3::new(
        middle,
        ((front - back) / span).atan(),
        ((right - left) / span).atan(),
    )
}

/// Places the root of `m` at the height, pitch and roll `hold`, shifted by `lift` in the frame of
/// its heading, tilted about a point `pivot` metres above its origin.
pub fn place(m: &mut Motion, hold: Vec3, lift: Vec3, pivot: f32) {
    let yaw = heading(m);
    let turn = yaw * Quat::from_rotation_x(hold.y) * Quat::from_rotation_z(hold.z);
    let up = Vec3::Y * pivot;
    m.root.place = m.root.at.with_y(hold.x) + yaw * lift + up - turn * up;
    m.root.turn = turn;
}

/// Returns a fresh rig of `body` for the individual of `seed` standing at `at` facing `facing`, which
/// keeps how far `old` has rolled and its wheel, so a roller set on a new spot or a follower snapped to
/// its owner goes on from the angle it showed instead of jumping back to its rest angle.
pub fn anew(old: &Motion, body: &Body, (at, facing): (Vec3, Vec3), seed: u64) -> Motion {
    let mut motion = Motion::new(body, at, facing, seed);
    motion.beat.roll = old.beat.roll;
    motion.wheel = old.wheel;
    motion
}
