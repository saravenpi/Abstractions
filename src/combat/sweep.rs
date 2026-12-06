//! The sweep of a blade between two frames against a hurtbox. The arm swings about the shoulder
//! and the blade turns about its grip, so the way from its pose last frame to its pose now is cut
//! into steps small enough that each chord stays on the arc, and the path of points down the blade
//! is followed step by step. A swing at 10 frames per second meets what it passed through, not only
//! what its two poses touch, and a fast swing at a low animal does not cut the corner over it.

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

/// The move of a blade over one frame: its grip and its tip last frame and now, and the point its
/// grip swings about, the shoulder, last frame and now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    /// The grip and the tip last frame.
    pub was: [Vec3; 2],
    /// The grip and the tip now.
    pub now: [Vec3; 2],
    /// The point the grip swings about, last frame and now.
    pub about: [Vec3; 2],
}

/// Returns `a` turned `share` of the way onto `b` at an even rate, its length eased from one to
/// the other; a line from one to the other when either is too short to turn.
fn turned(a: Vec3, b: Vec3, share: f32) -> Vec3 {
    let (la, lb) = (a.length(), b.length());
    if la < 1e-6 || lb < 1e-6 {
        return a.lerp(b, share);
    }
    let turn = Quat::IDENTITY.slerp(Quat::from_rotation_arc(a / la, b / lb), share);
    turn * (a / la) * (la + (lb - la) * share)
}

impl Stroke {
    /// Returns the stroke of a blade whose grip moves on a line from `was` to `now`.
    pub fn line(was: [Vec3; 2], now: [Vec3; 2]) -> Self {
        Self {
            was,
            now,
            about: [was[0], now[0]],
        }
    }

    /// Returns the blade, a grip and a tip, `share` of the way through the stroke: the shoulder
    /// moves on a line, the grip turns about it and the blade about the grip, each at an even rate.
    pub fn at(&self, share: f32) -> [Vec3; 2] {
        let (was, now, about) = (self.was, self.now, self.about);
        let centre = about[0].lerp(about[1], share);
        let grip = centre + turned(was[0] - about[0], now[0] - about[1], share);
        [grip, grip + turned(was[1] - was[0], now[1] - now[0], share)]
    }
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
/// its grip on a line, first comes within `pad` of the skin of `target`, as [`swing`] does.
pub fn sweep(was: [Vec3; 2], now: [Vec3; 2], target: &Capsule, pad: f32) -> Option<Contact> {
    swing(&Stroke::line(was, now), target, pad)
}

/// Returns where the blade of `stroke`, in render space, first comes within `pad` of the skin of
/// `target`: the half thickness of the blade. A blade that starts inside it meets it at once.
pub fn swing(stroke: &Stroke, target: &Capsule, pad: f32) -> Option<Contact> {
    let (was, now, about) = (stroke.was, stroke.now, stroke.about);
    let longest = |a: Vec3, b: Vec3| a.length().max(b.length());
    let far = about[0].distance(about[1])
        + longest(was[0] - about[0], now[0] - about[1])
        + longest(was[1] - was[0], now[1] - now[0]);
    let (centre, reach) = target.ball();
    if centre.distance(about[0]) > reach + far + pad {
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
        step(stroke.at(s0), stroke.at(s1), target, pad, (s0, s1))
    })
}
