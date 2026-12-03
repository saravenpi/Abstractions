//! Walking on legs: the gait clock, the feet, and the body held over them.

use std::f32::consts::{E, TAU};

use bevy::math::{Quat, Vec2, Vec3};

use super::feet::{Cue, Stride};
use super::gait::ramp;
use super::lag::paced;
use super::lane::lane;
use super::rig::{Detail, Drive, Motion};
use super::root::{heading, place, ride, travel};
use super::stance::{attitude, cap};
use super::tread::{plant, sketch};
use super::tune::{EASE, LEDGE, THUD};
use crate::life::body::Body;
use crate::space::footing::ANIMAL_STEP;

/// Seconds a body eases onto newly seated or handoff feet before leg reach snaps cleanly.
pub const HANDOFF: f32 = 1.1;

/// Returns what the feet of `m` are asked this step, at velocity `vel`, on legs `leg` long under `gravity`.
fn stride(m: &Motion, vel: Vec3, leg: f32, gravity: f32) -> Stride {
    let beat = (leg / gravity.max(0.1)).sqrt();
    let clock = &m.clock;
    let period = clock.stride / vel.length().max(1e-3);
    Stride {
        vel,
        swing: ((1.0 - clock.duty) * period).clamp(0.25 * beat, 1.2 * beat),
        stance: (clock.duty * period).min(2.0 * beat),
        lift: leg * (0.12 + 0.1 * clock.mix.trot + 0.05 * clock.mix.gallop),
        step: 0.12 * leg,
        reach: 0.6 * leg,
        duty: clock.duty,
    }
}

/// Returns the hip of every leg of `body` in the body frame of `m` and how far it reaches.
fn hips<'a>(m: &'a Motion, body: &'a Body) -> impl Iterator<Item = (Vec3, f32)> + 'a {
    body.legs.iter().map(move |l| {
        let hip = l
            .bones
            .first()
            .and_then(|&b| m.frame.rest.get(usize::from(b)))
            .map_or(Vec3::ZERO, |r| r.0);
        (hip, 0.97 * l.lengths.iter().sum::<f32>())
    })
}

/// Returns the cue of foot `i` of `body` under `m`, which may step out of phase if `free`. The legs of
/// a body that paces lift side by side. The rest of the feet of a body that spins turns with it, so
/// they step after it instead of twisting the legs.
pub fn cue(m: &Motion, body: &Body, i: usize, free: bool) -> Cue {
    let leg = &body.legs[i];
    let ranks = body.legs.iter().map(|l| l.rank + 1).max().unwrap_or(1);
    let lag = match m.frame.paces {
        true => paced(leg.side),
        false => m.clock.lag(body.legs.len(), ranks, leg.rank, leg.side),
    };
    let facing = m.brace.spun(heading(m));
    Cue {
        rest: m.root.at + facing * leg.rest.with_y(0.0),
        phase: m.clock.own(lag),
        free,
        lane: lane(m, body, i),
        hip: hips(m, body)
            .nth(i)
            .map_or((m.root.at, 0.0), |(hip, span)| {
                (m.root.at + facing * hip, span)
            }),
    }
}

/// Kicks the sink of `m` on legs `leg` long down when a foot landed in this step of a near body, and
/// returns the metres the body sinks under its hold after `dt` seconds. A body of full
/// [`super::tune::Tune::heft`] sinks about [`THUD`] hip heights on the leg that takes its weight, and a
/// spring as quick as the one that holds it over its feet brings it back up: kicked at `e` times its
/// angular frequency, a critically damped spring sinks exactly that far at its deepest. The sink lies
/// under the hold, so the reach of the legs, which caps the hold, never swallows it. A far body rides
/// its ground.
fn thud(m: &mut Motion, (leg, near): (f32, bool), dt: f32) -> f32 {
    if near && m.falls != 0 {
        let omega = 2.0 * TAU * m.tune.f;
        m.root.sink.vel -= E * THUD * leg * omega * m.tune.heft();
    }
    m.root.sink.step(&m.tune.body(), 0.0, dt)
}

/// Returns the height the body of `m` on legs of `body` is held at, held at `hold`, so that every planted
/// foot stays in reach of its hip, and clamps the hold spring's position and upward velocity when it
/// lowers the body. While it eases onto feet set down anew it lowers by no more than [`EASE`] hip heights
/// a second, and stops easing once in reach; else it drops into reach at once. It never sinks more
/// than [`ANIMAL_STEP`] legs under the ground under its root, however low a planted foot was left.
fn reach(m: &mut Motion, body: &Body, (was, hold): (f32, Vec3), dt: f32) -> f32 {
    let leg = body.height.max(0.05);
    let turn = heading(m) * Quat::from_rotation_x(hold.y) * Quat::from_rotation_z(hold.z);
    let cap = cap(&m.feet, hips(m, body), m.root.at, (turn, leg));
    let capped = hold.x.min(cap.max(m.root.floor - ANIMAL_STEP * leg));
    let held = if m.root.easing > 0.0 {
        let step = EASE * leg * dt;
        capped.clamp(was - step, was + step)
    } else {
        capped
    };
    if held <= capped {
        m.root.easing = (m.root.easing - dt).max(0.0);
    }
    if held < hold.x {
        m.root.hold.vel.x = m.root.hold.vel.x.min(0.0);
    }
    m.root.hold.at.x = held;
    held
}

/// Drops the body of `m`, held `was` metres high and sinking at `rate` metres per second, `dt`
/// seconds under `gravity` toward ground `floor` metres high, and returns its new height. A body
/// whose ground dropped away by more than a step, off a ledge or pushed off it, falls: it is not
/// carried down by its spring.
fn fall(m: &mut Motion, (was, rate): (f32, f32), (floor, gravity): (f32, f32), dt: f32) -> f32 {
    let rate = rate.min(0.0) - gravity * dt;
    let at = (was + rate * dt).max(floor);
    m.root.hold.at.x = at;
    m.root.hold.vel.x = if at > floor { rate } else { 0.0 };
    at
}

/// Returns the height, pitch and roll the body of `m` on the legs of `body` is held at after `dt`
/// seconds toward `target` under `gravity`: on its spring, kept in reach of its feet when the body
/// is near (`full`), or falling when the ground dropped away under it by more than a step.
fn held(
    m: &mut Motion,
    body: &Body,
    (target, gravity): (Vec3, f32),
    (full, dt): (bool, f32),
) -> Vec3 {
    let leg = body.height.max(0.05);
    let (was, rate) = (m.root.hold.at.x, m.root.hold.vel.x);
    let mut hold = m.root.hold.step(&m.tune.body(), target, dt);
    if was - target.x > ANIMAL_STEP * leg {
        hold.x = fall(m, (was, rate), (target.x, gravity), dt);
    } else if full {
        hold.x = reach(m, body, (was, hold), dt);
    }
    hold
}

/// Walks `m` for `dt` seconds as `drive` asks over `ground`.
pub fn step(m: &mut Motion, body: &Body, drive: &Drive, ground: &dyn Fn(Vec2) -> f32, dt: f32) {
    let leg = body.height.max(0.05);
    let vel = travel(m, drive, true, dt);
    let base = ride(m, ground, ANIMAL_STEP * leg + LEDGE * vel.length() * dt);
    let speed = vel.length();
    m.clock
        .advance((speed * dt, speed), (drive.gravity, leg), m.tune.lumber());
    let stride = stride(m, vel, leg, drive.gravity);
    let walking = ramp(0.0, 0.3 * (drive.gravity.max(0.1) * leg).sqrt(), speed);
    let target = match drive.detail {
        Detail::Full => {
            plant(m, body, (&stride, walking < 0.5), ground, dt);
            attitude(&m.feet, m.root.at, heading(m))
        }
        Detail::Cheap => {
            m.root.easing = HANDOFF;
            sketch(m, body, &stride, ground);
            attitude(&m.feet, m.root.at, heading(m)).with_x(base)
        }
    };
    let sink = thud(m, (leg, drive.detail == Detail::Full), dt);
    let full = drive.detail == Detail::Full;
    let hold = held(m, body, (target, drive.gravity), (full, dt));
    let bob =
        -leg * (0.015 + 0.03 * m.clock.mix.trot) * walking * (2.0 * TAU * m.clock.phase).cos();
    let sway = 0.015 * leg * m.idle.shift() * (1.0 - walking);
    place(m, hold, Vec3::new(sway, bob + sink, 0.0), leg);
}
