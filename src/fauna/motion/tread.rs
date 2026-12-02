//! Treading: every foot of a walking body stepped for one frame, near or far.
//!
//! A foot found far from under its hip was left behind by a body moved without walking: a teleport, a
//! network correction, a cave wall. It is set down under the hip at once. Swinging it there would draw
//! a leg stretched straight across the ground for a whole swing.

use bevy::math::{Vec2, Vec3};

use super::feet::{Foot, Stride, on};
use super::ik::unit;
use super::rig::{Detail, Motion};
use super::root::heading;
use super::tune::LOST;
use super::walk::{HANDOFF, cue};
use crate::life::body::Body;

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

/// Steps every planted or swinging foot of `m` by `dt` seconds, and sets a lost foot down under its hip.
fn tread(
    m: &mut Motion,
    body: &Body,
    (stride, slow): (&Stride, bool),
    ground: &dyn Fn(Vec2) -> f32,
    dt: f32,
) {
    let most = (m.feet.len() / 3).max(1);
    let lost = LOST * body.height.max(0.05);
    let mut up = m.feet.iter().filter(|f| !f.planted).count();
    for i in 0..m.feet.len() {
        let cue = cue(m, body, i, slow && up < most);
        let gone = (m.feet[i].at - cue.rest).with_y(0.0).length() > lost;
        if gone {
            m.feet[i] = Foot::new(on(ground, cue.rest.x, cue.rest.z));
            m.root.easing = m.root.easing.max(HANDOFF);
        } else if m.feet[i].step(&cue, stride, ground, dt) {
            up += 1;
        }
    }
}

/// Puts every foot of `m` where its phase says, on `ground` under it.
pub fn sketch(m: &mut Motion, body: &Body, stride: &Stride, ground: &dyn Fn(Vec2) -> f32) {
    let dir = unit(stride.vel, heading(m) * Vec3::NEG_Z);
    let length = m.clock.stride;
    for i in 0..m.feet.len() {
        let cue = cue(m, body, i, false);
        m.feet[i].sketch(&cue, stride, (ground, dir), length);
    }
}
