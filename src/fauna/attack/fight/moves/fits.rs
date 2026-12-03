//! The ground each move needs before it starts, and the guard of a run under way. A run (a charge, a
//! trample, a rush, a toss) needs clear ground to the robot: it stops a body length short of a ledge,
//! at the first rock or trunk its whiskers felt, and at the edge of its cave. A leap needs a landing
//! it can reach: no higher than the top of its arc, no deep drop, nothing in its way and no roof
//! under its arc. A spin needs no solid thing within its tail. Every move needs the room its body
//! rises into under the roof of a cave.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::super::super::area::Ground;
use super::super::super::span::Drawn;
use super::Move;
use super::tune::{LEAP_DROP, LEDGE, SAMPLE, WALL};
use crate::fauna::beast::Beast;
use crate::fauna::mind::ring::{HARD, SLOTS, slot, way};
use crate::player::BODY_RADIUS;

/// Most reads of the ground along one way, however long it is.
const READS: u32 = 512;

/// Returns true when a body running along the flat unit `way` must stop now: the mind of `beast`
/// found a cliff, deep water or a bank that way, or its whiskers a solid thing within `ahead` metres.
pub fn blocked(beast: &Beast, way: Vec2, ahead: f32) -> bool {
    let (mind, i) = (&beast.wits.mind, slot(way));
    mind.danger[i] >= HARD || mind.solid[i] < ahead
}

/// Returns the metres a body `length` metres long at `from` runs on `ground` along the flat unit way
/// `dir`, at most `most`: it stops a body length short of a ledge, where the ground rises or falls by
/// more than [`LEDGE`] between two reads, or of the edge of its cave, and at the first solid thing its
/// whiskers felt that way.
pub fn run(ground: &Ground, (from, dir): (Vec2, Vec2), (most, length): (f32, f32)) -> f32 {
    let reads = (((most + length) / SAMPLE).ceil() as u32).min(READS);
    let out = |at: Vec2| {
        ground
            .cave
            .is_some_and(|c| at.distance(c.center) > c.radius)
    };
    let mut was = (ground.height)(from);
    let mut edge = f32::INFINITY;
    for k in 1..=reads {
        let at = from + dir * (k as f32 * SAMPLE);
        let now = (ground.height)(at);
        if (now - was).abs() > LEDGE || out(at) {
            edge = (k - 1) as f32 * SAMPLE - length;
            break;
        }
        was = now;
    }
    edge.min((ground.free)(dir)).min(most).max(0.0)
}

/// Returns true when a leap of the body `drawn` from its root `from` to the ground under `to`, under
/// `gravity`, lands where it can: no higher than the top of its arc, no more than [`LEAP_DROP`] body
/// lengths lower, over ground that never rises into its arc, under the roof of its cave all the way,
/// within the cave, and with nothing its whiskers felt in the way.
pub fn leap(ground: &Ground, (from, to): (Vec3, Vec2), (drawn, gravity): (&Drawn, f32)) -> bool {
    let length = drawn.body.length;
    let rise = Move::Leap.rise(length, gravity);
    let (start, end) = ((ground.height)(from.xz()), (ground.height)(to));
    let span = to - from.xz();
    let reads = ((span.length() / SAMPLE).ceil() as u32).clamp(1, READS);
    let tall = top(drawn);
    let clear = (1..reads).all(|k| {
        let s = k as f32 / reads as f32;
        let at = from.xz() + span * s;
        let feet = start + (end - start) * s + 4.0 * rise * s * (1.0 - s);
        let roof = ground.cave.map_or(f32::INFINITY, |c| c.roof(at));
        (ground.height)(at) <= feet && feet + tall <= roof
    });
    let walled = ground
        .cave
        .is_some_and(|c| to.distance(c.center) > c.radius);
    let near = span.length() <= (ground.free)(span.normalize_or_zero()) + BODY_RADIUS;
    end - start <= rise && start - end <= LEAP_DROP * length && clear && !walled && near
}

/// Returns true when a body at `at` on `ground` spins its tail `tail` metres long round without
/// striking a solid thing its whiskers felt, or the wall of its cave.
pub fn spin(ground: &Ground, at: Vec2, tail: f32) -> bool {
    let free = (0..SLOTS).all(|i| (ground.free)(way(i)) >= tail);
    let walls = ground
        .cave
        .is_some_and(|c| at.distance(c.center) + tail > WALL * c.radius);
    free && !walls
}

/// Returns the metres over the ground under its root the highest part of the body `drawn` stands at
/// rest.
pub fn top(drawn: &Drawn) -> f32 {
    drawn.most(|_| true, |r| r.radius + r.from.y.max(r.to.y))
}

impl Move {
    /// Returns true when the ground lets the body `drawn`, its root at `root`, make the move at a robot
    /// `gap` metres off along the ground, under `gravity`: it rises no higher than the roof of its
    /// cave, a run reaches the robot over clear ground (see [`run`]), a leap lands where it can (see
    /// [`leap`]) and a spin swings clear (see [`spin`]).
    pub fn room(
        self,
        ground: &Ground,
        drawn: &Drawn,
        (root, gap): (Vec3, Vec2),
        gravity: f32,
    ) -> bool {
        let length = drawn.body.length;
        let tall = top(drawn) + self.rise(length, gravity);
        let headroom = ground.cave.is_none_or(|c| c.height >= tall);
        let (dist, dir) = (gap.length(), gap.normalize_or_zero());
        let reach = dist - drawn.fore() - BODY_RADIUS;
        let fits = match self {
            Move::Charge | Move::Trample | Move::Rush | Move::Toss => {
                run(ground, (root.xz(), dir), (dist, length)) >= reach
            }
            Move::Leap => leap(ground, (root, root.xz() + gap), (drawn, gravity)),
            Move::Spin => spin(ground, root.xz(), drawn.tail()),
            _ => true,
        };
        headroom && fits
    }
}
