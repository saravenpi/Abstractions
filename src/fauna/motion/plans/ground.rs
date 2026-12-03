//! Plans on the ground without legs: a snake's slither, a slime's ooze and a crystal's roll.

use std::f32::consts::TAU;

use bevy::math::{Quat, Vec2, Vec3};

use super::super::rig::{Drive, Motion};
use super::super::root::{heading, place, ride, slope, travel};
use super::super::spring::Follow;
use super::super::tune::ROLL_STILL;
use super::super::wheel::Wheel;
use crate::life::body::Body;

/// Moves the root of `m` level over `ground` and holds it on the slope there, riding the ground under
/// it; returns the speed.
fn creep(m: &mut Motion, body: &Body, drive: &Drive, ground: &dyn Fn(Vec2) -> f32, dt: f32) -> f32 {
    let speed = travel(m, drive, true, dt).length();
    ride(m, ground, f32::INFINITY);
    let under = slope(ground, m.root.at, heading(m), 0.25 * body.length.max(0.1));
    m.root.hold.step(&m.tune.body(), under, dt);
    speed
}

/// Slithers `m`: the head swings on a sine laid along the ground, which the spine then follows,
/// so the wave travels from head to tail. The wave grows with speed.
pub fn slither(m: &mut Motion, body: &Body, drive: &Drive, ground: &dyn Fn(Vec2) -> f32, dt: f32) {
    let length = body.length.max(0.1);
    let speed = creep(m, body, drive, ground, dt);
    let wave = 0.5 * length;
    m.beat.cycle = (m.beat.cycle + speed * dt / wave).rem_euclid(1.0);
    let size = 0.08 * length * speed / (speed + 0.25 * length);
    let (sin, cos) = (TAU * m.beat.cycle).sin_cos();
    let hold = m.root.hold.at;
    place(m, hold, Vec3::new(size * sin, 0.0, 0.0), 0.0);
    m.root.turn *= Quat::from_rotation_y(-(size * TAU / wave * cos).atan());
}

/// Oozes `m`: the blob stretches along its way and squashes down at constant volume, with a creeping wobble.
pub fn ooze(m: &mut Motion, body: &Body, drive: &Drive, ground: &dyn Fn(Vec2) -> f32, dt: f32) {
    let length = body.length.max(0.1);
    let speed = creep(m, body, drive, ground, dt);
    m.beat.cycle =
        (m.beat.cycle + dt * (0.5 + 0.8 * drive.excite) + speed * dt / length).rem_euclid(1.0);
    let stretch = 1.0 + 0.35 * speed / (speed + 0.5 * length);
    let wobble = TAU * m.beat.cycle;
    let long = stretch * (1.0 + 0.04 * (wobble + 1.3).sin());
    let tall = (1.0 + 0.07 * wobble.sin()) / stretch.sqrt();
    m.beat.squash = Vec3::new(1.0 / (long * tall), tall, long);
    let hold = m.root.hold.at;
    place(m, hold, Vec3::ZERO, 0.0);
}

/// Rolls `m` on the side outline of its body, spikes included: its axle rides as high over the ground
/// as the outline reaches below it, and it turns by the distance it goes over that height, so it never
/// slides, sinks or floats. A round body rolls, a block tips over its leading edge, a spiky ball tips
/// from spike to spike. Slower than [`ROLL_STILL`] it tips onto the face it leans toward, moving as
/// far as that roll carries it.
pub fn tumble(m: &mut Motion, body: &Body, drive: &Drive, ground: &dyn Fn(Vec2) -> f32, dt: f32) {
    if m.wheel.is_none() {
        m.wheel = Some(Wheel::of(body, &m.frame));
    }
    let Some(wheel) = m.wheel else {
        return;
    };
    let vel = travel(m, drive, true, dt);
    ride(m, ground, f32::INFINITY);
    let yaw = heading(m);
    let under = slope(ground, m.root.at, yaw, wheel.reach.max(0.05));
    let ahead = yaw * Vec3::NEG_Z;
    let mut angle = wheel.rolled(m.beat.roll, ahead.dot(vel) * dt / under.y.cos().max(0.2));
    if vel.length() < ROLL_STILL {
        let tipped = wheel.settle(angle, drive.gravity, dt);
        m.root.at += ahead * wheel.height(angle) * (tipped - angle);
        angle = tipped;
    }
    m.beat.roll = angle.rem_euclid(TAU);
    lay(m, &wheel, under, ground);
}

/// Returns the turn that takes +Y to the normal of the ground plane `under` (height, pitch and roll)
/// seen from a body turned by `yaw`, its slopes along and across the heading both kept.
fn tilted(yaw: Quat, under: Vec3) -> Quat {
    let normal = Vec3::new(-under.z.tan(), 1.0, under.y.tan()).normalize();
    yaw * Quat::from_rotation_arc(Vec3::Y, normal)
}

/// Returns the metres `ground` rises above the plane through `at` turned by `tilt`, at most, `reach`
/// metres ahead, behind and to each side of `at` on that plane, or 0 where it stays below: how far a
/// body that far across must be lifted off the plane so that no part of it goes into a hollow.
fn hollow(ground: &dyn Fn(Vec2) -> f32, at: Vec3, tilt: Quat, reach: f32) -> f32 {
    [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z]
        .into_iter()
        .map(|way| at + tilt * (way * reach))
        .map(|p| ground(Vec2::new(p.x, p.z)) - p.y)
        .fold(0.0, f32::max)
}

/// Sets the root of `m` on the ground plane `under` (height, pitch and roll) at the angle it has
/// rolled: its axle over the ground under the root by the height `wheel` gives, along the normal of
/// the plane, lifted out of any hollow of `ground` the plane cuts within its reach, and its body
/// turned about the axle. The plane comes straight from the ground, never from a spring, so the
/// outline touches the ground on every frame.
fn lay(m: &mut Motion, wheel: &Wheel, under: Vec3, ground: &dyn Fn(Vec2) -> f32) {
    let floor = m.root.hold.at.x;
    m.root.hold = Follow::new(Vec3::new(floor, under.y, under.z), Vec3::ZERO);
    let tilt = tilted(heading(m), under);
    let turn = tilt * Wheel::spin(m.beat.roll);
    let base = m.root.at.with_y(floor);
    let lift = hollow(ground, base, tilt, wheel.reach);
    let axle = base + tilt * Vec3::Y * wheel.height(m.beat.roll) + Vec3::Y * lift;
    m.root.place = axle - turn * wheel.hub;
    m.root.turn = turn;
}
