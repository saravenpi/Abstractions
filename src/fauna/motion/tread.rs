//! Treading: every foot of a walking body stepped for one frame, near or far, and the feet that landed.
//!
//! A foot found far from under its hip was left behind by a body moved without walking: a teleport, a
//! network correction, a cave wall. It is set down under the hip at once. Swinging it there would draw
//! a leg stretched straight across the ground for a whole swing. The feet of a side of a body that
//! paces lift together.

use bevy::math::{Vec2, Vec3};

use super::feet::{Foot, Stride, on};
use super::ik::unit;
use super::rig::{Detail, Motion};
use super::root::heading;
use super::tune::LOST;
use super::walk::{HANDOFF, cue};
use crate::life::body::Body;

/// Marks foot `i` of `m` as landed in this step when it is planted now and was not, `was`.
fn fell(m: &mut Motion, i: usize, was: bool) {
    if !was && i < 64 && m.feet.get(i).is_some_and(|f| f.planted) {
        m.falls |= 1u64 << i;
    }
}

/// Steps every foot of `m` over `ground`: few feet at a time step out of phase while `slow`. Feet that
/// were sketched far away are planted where they stand first, and the body eases onto them.
pub fn plant(
    m: &mut Motion,
    body: &Body,
    (stride, slow): (&Stride, bool),
    ground: &dyn Fn(Vec2) -> f32,
    dt: f32,
) {
    if m.detail != Some(Detail::Full) {
        for foot in &mut m.feet {
            *foot = Foot::new(on(ground, foot.at.x, foot.at.z));
        }
        m.root.easing = m
            .root
            .easing
            .max(HANDOFF * f32::from(m.detail == Some(Detail::Cheap)));
    }
    if m.feet.iter_mut().fold(false, |hit, f| f.seat(ground) | hit) {
        m.root.easing = m.root.easing.max(HANDOFF);
    }
    tread(m, body, (stride, slow), ground, dt);
}

/// Returns the bit of the side of leg `i` of `body`: 1 left, 2 right.
fn side(body: &Body, i: usize) -> u8 {
    1 << u8::from(body.legs[i].side > 0)
}

/// Steps every planted or swinging foot of `m` by `dt` seconds, and sets a lost foot down under its hip.
/// A body that spins lifts half its feet at a time instead of a third.
/// The feet of a body that paces lift with the first foot of their side that lifts, so a foot sent up
/// early by its reach never leaves its side out of step.
fn tread(
    m: &mut Motion,
    body: &Body,
    (stride, slow): (&Stride, bool),
    ground: &dyn Fn(Vec2) -> f32,
    dt: f32,
) {
    let most = (m.feet.len() / if m.brace.turn == 0.0 { 3 } else { 2 }).max(1);
    let lost = LOST * body.height.max(0.05);
    let mut up = m.feet.iter().filter(|f| !f.planted).count();
    let mut sides = 0u8;
    for i in 0..m.feet.len() {
        let along = m.frame.paces && sides & side(body, i) != 0;
        let cue = cue(m, body, i, (slow && up < most) || along);
        let was = m.feet[i].planted;
        let gone = (m.feet[i].at - cue.rest).with_y(0.0).length() > lost;
        if gone {
            m.feet[i] = Foot::new(on(ground, cue.rest.x, cue.rest.z));
            m.root.easing = m.root.easing.max(HANDOFF);
        } else if m.feet[i].step(&cue, stride, ground, dt) {
            up += 1;
            sides |= side(body, i);
        }
        fell(m, i, was || gone);
    }
    if m.frame.paces {
        follow(m, body, (stride, sides), ground, dt);
    }
}

/// Lifts every planted foot of `m` on the `sides` where a foot lifted in this step, which it already
/// stepped before that foot lifted, when it is a step from where it lands.
fn follow(
    m: &mut Motion,
    body: &Body,
    (stride, sides): (&Stride, u8),
    ground: &dyn Fn(Vec2) -> f32,
    dt: f32,
) {
    for i in 0..m.feet.len() {
        if m.feet[i].planted && sides & side(body, i) != 0 {
            let cue = cue(m, body, i, true);
            m.feet[i].step(&cue, stride, ground, dt);
        }
    }
}

/// Puts every foot of `m` where its phase says, on `ground` under it.
pub fn sketch(m: &mut Motion, body: &Body, stride: &Stride, ground: &dyn Fn(Vec2) -> f32) {
    let dir = unit(stride.vel, heading(m) * Vec3::NEG_Z);
    let length = m.clock.stride;
    for i in 0..m.feet.len() {
        let cue = cue(m, body, i, false);
        let was = m.feet[i].planted;
        m.feet[i].sketch(&cue, stride, (ground, dir), length);
        fell(m, i, was);
    }
}
