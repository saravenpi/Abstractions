//! The sweep of a blade between two frames against a hurtbox. The blade turns about its grip, so
//! the way from its pose last frame to its pose now is cut into steps small enough that each chord
//! stays on the arc, and the path of points down the blade is followed step by step. A swing at
//! 10 frames per second meets what it passed through, not only what its two poses touch.

use bevy::prelude::*;

use super::shape::{Capsule, nearest};
use super::tune::{SWEEP_SAMPLES, SWEEP_STEPS, SWEEP_TRAVEL, SWEEP_TURN};

/// Where a sweep first touches a hurtbox.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    /// The point on the skin of the hurtbox, in render space.
    pub at: Vec3,
    /// The unit normal out of the skin there.
    pub normal: Vec3,
    /// How far through the move it touches, 0 at the pose of last frame to 1 at the pose now.
    pub share: f32,
}

/// Returns the blade `share` of the way from `was` to `now`, each a grip and a tip: the grip moves
/// on a line, the blade turns about it at an even rate and its length eases from one to the other.
pub fn blade_at(was: [Vec3; 2], now: [Vec3; 2], share: f32) -> [Vec3; 2] {
    let grip = was[0].lerp(now[0], share);
    let (a, b) = (was[1] - was[0], now[1] - now[0]);
    let (la, lb) = (a.length(), b.length());
    if la < 1e-6 || lb < 1e-6 {
        return [grip, grip + a.lerp(b, share)];
    }
    let turn = Quat::IDENTITY.slerp(Quat::from_rotation_arc(a / la, b / lb), share);
    [grip, grip + turn * (a / la) * (la + (lb - la) * share)]
}

/// Returns how many steps the move from `was` to `now` is cut into: enough that the blade turns at
/// most [`SWEEP_TURN`] and its tip travels at most [`SWEEP_TRAVEL`] in each, at most [`SWEEP_STEPS`].
pub fn steps(was: [Vec3; 2], now: [Vec3; 2]) -> u32 {
    let (a, b) = (was[1] - was[0], now[1] - now[0]);
    let turn = if a.length_squared() > 1e-12 && b.length_squared() > 1e-12 {
        a.angle_between(b) / SWEEP_TURN
    } else {
        0.0
    };
    let travel = was[1].distance(now[1]).max(was[0].distance(now[0])) / SWEEP_TRAVEL;
    (turn.max(travel).ceil() as u32).clamp(1, SWEEP_STEPS)
}

/// Returns where the segment `(p, q)` comes within `pad` of the skin of `target`, and how far along
/// the segment, or nothing when it stays clear.
fn graze((p, q): (Vec3, Vec3), target: &Capsule, pad: f32) -> Option<(Vec3, Vec3, f32)> {
    let (on, axis) = nearest((p, q), (target.from, target.to));
    if on.distance(axis) > target.radius + pad {
        return None;
    }
    let normal = (on - axis).normalize_or((p - q).normalize_or(Vec3::Y));
    let along = (on - p).length() / p.distance(q).max(1e-6);
    Some((axis + normal * target.radius, normal, along))
}

/// Returns the first contact in the step from blade `a` to blade `b`, which spans the shares `from`
/// to `to` of the move: the paths of the sample points first, earliest wins, then the blade `b`.
fn step(
    a: [Vec3; 2],
    b: [Vec3; 2],
    target: &Capsule,
    pad: f32,
    (from, to): (f32, f32),
) -> Option<Contact> {
    let point = |blade: [Vec3; 2], s: f32| blade[0].lerp(blade[1], s);
    let path = SWEEP_SAMPLES
        .iter()
        .filter_map(|s| graze((point(a, *s), point(b, *s)), target, pad))
        .min_by(|x, y| x.2.total_cmp(&y.2))
        .map(|(at, normal, t)| (at, normal, from + (to - from) * t));
    path.or_else(|| graze((b[0], b[1]), target, pad).map(|(at, normal, _)| (at, normal, to)))
        .map(|(at, normal, share)| Contact { at, normal, share })
}

/// Returns where the blade that moved from `was` to `now`, each a grip and a tip in render space,
/// first comes within `pad` of the skin of `target`: the half thickness of the blade. A blade
/// that starts inside it meets it at once.
pub fn sweep(was: [Vec3; 2], now: [Vec3; 2], target: &Capsule, pad: f32) -> Option<Contact> {
    let (centre, reach) = target.ball();
    let far = [was[0], was[1], now[0], now[1]]
        .iter()
        .map(|p| p.distance(was[0]))
        .fold(0.0, f32::max);
    if centre.distance(was[0]) > reach + far + pad {
        return None;
    }
    if let Some((at, normal, _)) = graze((was[0], was[1]), target, pad) {
        return Some(Contact {
            at,
            normal,
            share: 0.0,
        });
    }
    let n = steps(was, now);
    (0..n).find_map(|k| {
        let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let (a, b) = (blade_at(was, now, s0), blade_at(was, now, s1));
        step(a, b, target, pad, (s0, s1))
    })
}
