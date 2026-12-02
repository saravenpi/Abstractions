//! The flight of a glob of spit: thrown from the mouth at a speed the body can give it, it falls
//! under the gravity of the planet, is slowed by its air, and ends on the ground or on what it
//! touches. Everything here is in the flat frame of the animal that spat, +Y up.

use std::f32::consts::PI;

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::touch::{Rod, apart, standing};
use super::tune::{GLOB_LIFE, SPIT_FROUDE, SPLASH};
use crate::fauna::senses::tune::ROBOT_KG;

/// Seconds of one step of a flight worked out ahead of time.
pub const STEP: f32 = 0.02;

/// Density of spit in kilograms per cubic metre: water.
const WET: f32 = 1000.0;

/// Returns the metres per second a spit leaves the mouth of a body `length` metres long at, under
/// `gravity`: [`SPIT_FROUDE`] times the speed that size and that gravity give.
pub fn muzzle_speed(length: f32, gravity: f32) -> f32 {
    SPIT_FROUDE * (gravity.max(0.0) * length.max(0.0)).sqrt()
}

/// Returns the metres a spit of a body `length` metres long carries over level ground in still air,
/// thrown at 45 degrees: its speed squared over the gravity, which the gravity drops out of.
pub fn range(length: f32) -> f32 {
    SPIT_FROUDE * SPIT_FROUDE * length.max(0.0)
}

/// Returns the velocity that throws a glob from `from` at `speed` so that, with no air, it comes down
/// on `to` under `gravity`, on the lower of the two arcs. A place out of range gets the 45 degree
/// throw, which falls short of it.
pub fn lob(from: Vec3, to: Vec3, gravity: f32, speed: f32) -> Vec3 {
    let gap = to - from;
    let (far, high) = (gap.xz().length().max(0.1), gap.y);
    let (v2, g) = (speed * speed, gravity.max(1e-3));
    let root = v2 * v2 - g * (g * far * far + 2.0 * high * v2);
    let slope = if root >= 0.0 {
        (v2 - root.sqrt()) / (g * far)
    } else {
        1.0
    };
    let angle = slope.atan();
    let flat = gap.with_y(0.0).normalize_or(Vec3::NEG_Z);
    flat * speed * angle.cos() + Vec3::Y * speed * angle.sin()
}

/// Returns where a glob at `at` with velocity `vel` is `dt` seconds on, and its new velocity, under
/// `gravity` and the drag `drag` of the air per metre flown: the gravity pulls it down, then its speed
/// falls as e^(-drag·distance), the quadratic drag of a sphere, then the step moves it.
pub fn fly(at: Vec3, vel: Vec3, (gravity, drag): (f32, f32), dt: f32) -> (Vec3, Vec3) {
    let vel = vel - Vec3::Y * gravity * dt;
    let vel = vel * (-drag * vel.length() * dt).exp();
    (at + vel * dt, vel)
}

/// Returns where a glob thrown from `from` with velocity `vel` stops, in `air` (the gravity and the
/// drag per metre): the first place on its arc at or under `ground`, the height of the ground over
/// `(x, z)`, so a hill in its way stops it. It flies [`GLOB_LIFE`] seconds at most.
pub fn flight(from: Vec3, vel: Vec3, air: (f32, f32), ground: &dyn Fn(Vec2) -> f32) -> Vec3 {
    let (mut at, mut vel) = (from, vel);
    for _ in 0..(GLOB_LIFE / STEP) as usize {
        (at, vel) = fly(at, vel, air, STEP);
        if at.y <= ground(at.xz()) {
            break;
        }
    }
    at
}

/// Returns the velocity that throws a glob from `from` at `speed` to come down near `to` in `air`
/// (the gravity and the drag per metre): the throw for no air, aimed past `to` by as much as the air
/// makes that throw fall short.
pub fn aimed(from: Vec3, to: Vec3, air: (f32, f32), speed: f32) -> Vec3 {
    let first = lob(from, to, air.0, speed);
    let fell = flight(from, first, air, &|_| to.y);
    let short = (to - fell).with_y(0.0);
    lob(from, to + short, air.0, speed)
}

/// Returns true when a glob of `radius` metres that flew from `was` to `now` this frame touched a
/// robot whose middle is at `robot`.
pub fn hits((was, now): (Vec3, Vec3), robot: Vec3, radius: f32) -> bool {
    let flown = Rod {
        from: was,
        to: now,
        radius,
    };
    apart(&flown, &standing(robot)) <= 0.0
}

/// Returns the energy in joules that harms and the momentum in kilogram metres per second of a glob
/// of `radius` metres that meets the robot at `speed` metres per second. The robot is a free body:
/// the glob lands with the reduced mass of the two, and only [`SPLASH`] of the energy harms.
pub fn force(radius: f32, speed: f32) -> (f32, f32) {
    let mass = WET * 4.0 / 3.0 * PI * radius.max(0.0).powi(3);
    let met = mass * ROBOT_KG / (mass + ROBOT_KG);
    (SPLASH * 0.5 * met * speed * speed, met * speed)
}
