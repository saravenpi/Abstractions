//! The landing roll, the dodge roll and the tumble: a tucked or flailing body whose trunk turns
//! whole turns about the ground, as far as the distance it really travels says, and always ends
//! upright.
//!
//! The dodge roll keeps to these rules of character animation:
//!
//! - Short anticipation for a move of the player: the dash starts on the press and the body dips
//!   into its tuck in [`DODGE_TURN`] while it already moves, where an enemy would wind up long
//!   (https://www.gamedeveloper.com/production/the-12-principles-of-animation-in-video-games).
//! - Squash and stretch on a rigid robot come from the pose, not from scale: the body balls up
//!   deepest through the middle of the roll and opens again to rise (same source).
//! - The body is a wheel: the trunk turns by the distance it rolls over, one turn per
//!   [`ROLL_RADIUS`] times a full turn, as a stride wheel drives a gait by distance and not by
//!   time (https://discussions.unity.com/threads/surveyor-wheel-technique.251435/), so the body
//!   never spins on the spot or skates along the ground.
//! - Slow in and slow out: the turn eases in over [`TURN_EASE`] of its way and out again, and the
//!   pelvis follows the low arc of the tucked body over the ground, laid on it by
//!   `touch::grounded`.
//! - Follow-through after control: the dash hands the body back to the walk while it is still
//!   rising, and the pose blends back to the feet over `ROLL_SECONDS`.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::tune::{
    DODGE_TURN, FLAIL, ROLL_RADIUS, SETTLE_RATE, SPIN_HELD, SPIN_MAX, TUMBLE_LOST, TUMBLE_RADIUS,
    TURN_EASE,
};
use super::{Touch, touch};
use crate::avatar::air::mix;
use crate::avatar::clock::{Clock, even, ramp, spring};
use crate::avatar::pose::{Core, Limb, Pose};
use crate::avatar::{AvatarPose, Mode};
use crate::gear::Mode as Flight;
use crate::gear::tune::{ROLL_DAMP, ROLL_TIME};

/// Returns the distance in meters a landing roll of the gear carries a body that starts it at
/// `speed` meters per second along the ground: the speed shed at the rate of the roll, for its time.
fn reach(speed: f32) -> f32 {
    speed / ROLL_DAMP * (1.0 - (-ROLL_DAMP * ROLL_TIME).exp())
}

/// Returns the whole turns the trunk makes in the roll of `input`, signed: about the right axis
/// (`x`, positive forward over the head) and about the way ahead (`y`, positive over the right).
///
/// A roll goes once over the head the way the body came in, or once over the side it mostly
/// travels to. A dodge goes once over the head or the side its dash mostly goes to, whatever its
/// speed. A tumble turns about the way it came in as often as its radius rolls over the distance
/// `reach` the gear carries it, rounded on each axis, so it also ends upright.
pub fn turns(input: &AvatarPose, reach: f32) -> Vec2 {
    let way = Vec2::new(-input.struck.z, input.struck.x);
    if input.dodge > 0.0 && way.y.abs() > way.x.abs() {
        return Vec2::Y * way.y.signum();
    }
    match touch(Flight::Roll, input.struck, input.lost, 0.0) {
        Touch::Tumble => {
            let whole = (reach / (TAU * TUMBLE_RADIUS)).round().max(1.0);
            (way.normalize_or(Vec2::X) * whole).round()
        }
        Touch::Side => Vec2::Y * way.y.signum(),
        _ if way.x < 0.0 => Vec2::NEG_X,
        _ => Vec2::X,
    }
}

/// Returns the whole turn nearest to `angle` on the side it turns to at `rate`: the next one only
/// once it is a quarter turn past the last, so a trunk that overshoots never goes round again.
fn whole(angle: f32, rate: f32) -> f32 {
    let turns = angle / TAU;
    TAU * match rate {
        rate if rate > 0.5 => (turns - 0.25).ceil(),
        rate if rate < -0.5 => (turns + 0.25).floor(),
        _ => turns.round(),
    }
}

/// Eases a trunk left part way through a turn on to a whole turn, then drops the whole turns,
/// which shows nothing.
fn settle(clock: &mut Clock, dt: f32) {
    for axis in 0..2 {
        let (angle, rate) = (clock.turn[axis], clock.turn_rate[axis]);
        let goal = whole(angle, rate);
        let (offset, rate) = spring(angle - goal, rate, SETTLE_RATE, dt);
        let done = offset.abs() < 1e-3 && rate.abs() < 0.05;
        clock.turn[axis] = if done { 0.0 } else { goal + offset };
        clock.turn_rate[axis] = if done { 0.0 } else { rate };
    }
}

/// Returns how far through its turns the trunk of a roll is: as far as the body is through the
/// distance the roll carries it, or through the time of the roll if something holds it back.
/// The roll of a dodge of `dodge` seconds turns by the distance it rolls once tucked, one turn
/// per [`ROLL_RADIUS`] of wheel, eased over [`TURN_EASE`] at each end; a dash a wall stops still
/// turns by the clock, after the dip of [`DODGE_TURN`] and before the body opens, so the body is
/// upright when the dodge ends.
fn along(clock: &Clock, dodge: f32) -> f32 {
    if dodge > 0.0 {
        let (lead, tail) = DODGE_TURN;
        let timed = even(lead, dodge - tail, TURN_EASE, clock.rolling);
        return timed.max(even(0.0, TAU * ROLL_RADIUS, TURN_EASE, clock.rolled));
    }
    let travelled = clock.rolled / clock.reach.max(0.05);
    travelled.max(clock.rolling / ROLL_TIME).min(1.0)
}

/// Turns the trunk of a body in the state `input` on by `dt` seconds.
///
/// While it rolls, the trunk is as far through its turns as [`along`] says, never turning faster
/// than [`SPIN_MAX`]. The turns follow the way the body goes, see [`turns`], and are held once it
/// moves slower than [`SPIN_HELD`]; a dodge keeps the turns it picked as it began. The distance
/// of a dodge counts once the body is tucked. Any other time a trunk left part way finishes its
/// turn.
pub fn spin(clock: &mut Clock, input: &AvatarPose, dt: f32) {
    if input.mode != Mode::Roll {
        (clock.rolled, clock.rolling) = (0.0, 0.0);
        return settle(clock, dt);
    }
    let (fresh, dodging) = (clock.rolling == 0.0, input.dodge > 0.0);
    if fresh {
        (clock.reach, clock.quick) = (reach(input.speed), dodging);
    }
    if fresh || (!dodging && input.struck.length() > SPIN_HELD) {
        clock.spins = turns(input, clock.reach);
    }
    let tucked = !dodging || clock.rolling >= DODGE_TURN.0;
    clock.rolled += input.speed * dt * f32::from(u8::from(tucked));
    clock.rolling += dt;
    let along = along(clock, input.dodge);
    let goal = clock.spins * TAU * along;
    let moved = (goal - clock.turn).clamp_length_max(SPIN_MAX * dt);
    clock.turn += moved;
    clock.turn_rate = match clock.turn == goal {
        true => Vec2::ZERO,
        false => moved / dt.max(1e-4),
    };
}

/// Returns the limbs of a tumbling body flung about, each at its own slow rate, so that none
/// moves further in a frame than a joint may.
fn flail(clock: &Clock) -> Pose {
    let (a, b, c) = (
        clock.wave(3.7, 0.0),
        clock.wave(4.3, 1.3),
        clock.wave(3.1, 2.1),
    );
    Pose::default()
        .with(Core::Pitch, 0.1)
        .with(Core::Spine, 0.25 + 0.2 * c)
        .with(Core::Twist, 0.25 * b)
        .with(Core::HeadPitch, -0.3 + 0.3 * a)
        .pair(Limb::Shoulder, 0.7 + 0.4 * a, 0.7 - 0.4 * a)
        .pair(Limb::ArmOut, 1.0 + 0.35 * b, 1.0 + 0.35 * c)
        .pair(Limb::Elbow, 0.6 + 0.35 * c, 0.6 + 0.35 * a)
        .pair(Limb::Hip, 0.5 + 0.4 * b, 0.5 - 0.4 * c)
        .pair(Limb::LegOut, 0.3 + 0.2 * a, 0.3 - 0.2 * b)
        .pair(Limb::Knee, 0.8 + 0.4 * c, 0.8 - 0.4 * a)
}

/// Returns the body of a roll: chin in, knees to the chest, arms wrapped in front. A dodge balls
/// up deeper; a landing roll keeps the shallower tuck, which a body coming off a fast landing
/// reaches without a joint jumping in a frame. After a crash, as far as it lost more speed than a
/// roll takes, the limbs flail out of the tuck. The turn of the trunk comes from the clock, see
/// [`spin`].
pub fn roll(input: &AvatarPose, clock: &Clock) -> Pose {
    let deep = f32::from(u8::from(input.dodge > 0.0));
    let at = |landing: f32, dodging: f32| landing + (dodging - landing) * deep;
    let tuck = Pose::default()
        .with(Core::Pitch, at(0.2, 0.35))
        .with(Core::Spine, at(0.5, 0.6))
        .with(Core::HeadPitch, at(-0.5, -0.85))
        .both(Limb::Hip, at(1.3, 1.55))
        .both(Limb::Knee, at(1.5, 1.65))
        .both(Limb::Ankle, at(-0.2, -0.3))
        .both(Limb::LegOut, at(0.12, 0.1))
        .both(Limb::Shoulder, at(1.0, 1.2))
        .both(Limb::ArmOut, at(0.35, 0.3))
        .both(Limb::Elbow, at(1.1, 1.4));
    let wild = FLAIL * ramp(TUMBLE_LOST.0, TUMBLE_LOST.1, input.lost);
    mix(&tuck, &flail(clock), wild)
}
