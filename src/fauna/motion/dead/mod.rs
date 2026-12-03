//! The death of a body, in its body frame over level ground: a body off the ground drops to it, the
//! legs buckle, the torso sinks onto its belly and rolls onto its side, the neck and the head sag to
//! the ground, the tail drops and the limbs go limp. Every part ends on the ground or on the body, and
//! where it ends depends only on the body and the key of its carcass, so every player sees it lie the
//! same, and a carcass drawn again lies as it fell.
//!
//! Each part moves at its joint, from where it hangs from its parent as the body stood, to where it
//! hangs on the belly, to where it hangs as it stays, so no part leaves its socket. No part goes under
//! the ground on the way: the whole body is held over it. No limb goes into the torso or another limb,
//! as it lies or on the way: each turns at its joint until it rests on what it met.

mod clock;
mod drape;
mod hull;
mod pick;
mod pill;
pub mod tune;

#[cfg(test)]
mod rig;
#[cfg(test)]
mod tests_fall;
#[cfg(test)]
mod tests_lie;
#[cfg(test)]
mod tests_pill;

use bevy::math::{Quat, Vec3};

use super::pose::Placed;
use crate::life::body::Body;
use crate::universe::hash::{Rng, child};
use clock::{Class, classes, end, mix, pace, weights};
use drape::drape;
use hull::{Shape, locals, lowest};
use pick::{hang, rolls};
use pill::push;
use tune::{CLEAR, DELAY};

/// Salt of the moments the legs of a carcass buckle, drawn from its key.
const START_KEY: u64 = 0xB0C1;

/// The fall of one body that died.
#[derive(Debug, Clone, PartialEq)]
pub struct Fall {
    /// The shape of the body.
    shape: Shape,
    /// The beat that moves each part.
    classes: Vec<Class>,
    /// Each part where it hung from its parent as it died, the root in the body frame.
    from: Vec<Placed>,
    /// Each part where it hangs from its parent with the body on its belly.
    kneel: Vec<Placed>,
    /// Each part where it hangs from its parent as the body stays.
    lie: Vec<Placed>,
    /// Every part as the body stays, in the body frame.
    rest: Vec<Placed>,
    /// Fall times after landing at which the front and the hind legs start to buckle.
    starts: [f32; 2],
    /// Seconds of one fall time.
    pace: f32,
    /// Metres the body was over the ground as it died.
    air: f32,
    /// Metres, zero or less, the body was in the ground as it died: it comes out of it as it falls.
    sunk: f32,
    /// Gravity in metres per second squared.
    gravity: f32,
}

/// Returns the lowest point over the ground of the parts of `pose` with the corners `own`.
fn low(pose: &[Placed], own: &[Vec<Vec3>]) -> f32 {
    pose.iter()
        .zip(own)
        .map(|(&(at, rot, _), points)| lowest(points, (at, rot)))
        .fold(f32::INFINITY, f32::min)
}

/// Raises the whole of `pose`, whose parts have the corners `own`, until none of it is under `floor`.
fn lift(pose: &mut [Placed], own: &[Vec<Vec3>], floor: f32) {
    let low = low(pose, own);
    if low.is_finite() && low < floor {
        pose.iter_mut().for_each(|p| p.0.y += floor - low);
    }
}

/// Returns every part of `body` lying dead as the carcass of key `key` stays, in its body frame: the
/// pose a fall of that body ends in.
pub fn lain(body: &Body, key: u64) -> Vec<Placed> {
    let shape = Shape::stood(body, key);
    let (_, lie) = rolls(body, &shape, key);
    drape(body, &shape, (lie, key))
}

impl Fall {
    /// Returns the fall of `body`, the carcass of key `key`, from the pose `start` it died in, in its
    /// body frame, under `gravity`.
    pub fn new(body: &Body, key: u64, start: &[Placed], gravity: f32) -> Self {
        let shape = Shape::stood(body, key);
        let (belly, side) = rolls(body, &shape, key);
        let rest = drape(body, &shape, (side, key));
        let kneel = locals(&drape(body, &shape, (belly, key)), &shape.parents);
        let mut rng = Rng::new(child(key, START_KEY));
        let starts = [DELAY * rng.unit() as f32, DELAY * rng.unit() as f32];
        let air = low(start, &shape.own) - CLEAR;
        let air = if air.is_finite() { air } else { 0.0 };
        Self {
            classes: classes(body, &shape),
            from: locals(start, &shape.parents),
            kneel,
            lie: locals(&rest, &shape.parents),
            rest,
            starts,
            pace: pace(body.height, gravity),
            air: air.max(0.0),
            sunk: air.min(0.0),
            gravity: gravity.max(0.1),
            shape,
        }
    }

    /// Returns the seconds the body takes to drop to the ground.
    fn landing(&self) -> f32 {
        (2.0 * self.air / self.gravity).sqrt()
    }

    /// Returns whether the body lies still `t` seconds after it died.
    pub fn done(&self, t: f32) -> bool {
        t >= self.landing() + end() * self.pace
    }

    /// Fills `out` with every part of the body `t` seconds after it died, in its body frame.
    pub fn pose(&self, t: f32, out: &mut Vec<Placed>) {
        out.clear();
        if self.done(t) {
            out.extend_from_slice(&self.rest);
            return;
        }
        let drop = (0.5 * self.gravity * t * t).min(self.air);
        let s = (t - self.landing()) / self.pace;
        let n = self.from.len().min(self.kneel.len()).min(self.lie.len());
        for i in 0..n {
            let placed = self.part(i, (s, drop), out);
            out.push(placed);
        }
        let floor = CLEAR + self.sunk * (1.0 - (s / end()).clamp(0.0, 1.0));
        lift(out, &self.shape.own, floor);
    }

    /// Returns part `i` `s` fall times after landing, the body `drop` metres lower, hanging from its
    /// parent as `out` has it and turned at its joint out of the limbs of `out` it went into.
    fn part(&self, i: usize, (s, drop): (f32, f32), out: &[Placed]) -> Placed {
        let (k, roll, pitch) = weights(self.classes[i], s, self.starts);
        let local = mix(mix(self.from[i], self.kneel[i], k), self.lie[i], roll);
        let Some(p) = self.shape.parents[i] else {
            let turn = Quat::from_rotation_x(pitch) * local.1;
            return (local.0 - Vec3::Y * drop, turn, local.2);
        };
        let (at, rot, scale) = hang(out[p], local);
        let laid = 1u64.checked_shl(i as u32).map_or(u64::MAX, |bit| bit - 1);
        (at, push(&self.shape, i, (at, rot), (out, laid)), scale)
    }
}
