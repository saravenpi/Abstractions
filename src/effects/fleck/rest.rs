//! How a fleck meets the ground. A drop or a spark ends where it lands. A chunk of rock or soil
//! bounces once, losing most of its speed, then slides with the friction of loose rock: on ground
//! gentler than its friction angle it stops and rests, on steeper ground it slides on down. Which
//! ground it meets is the terrain, or the plane its thrower names when that plane lies under the
//! terrain, as the floor of a cave does.

use bevy::prelude::*;

use super::pool::Fleck;
use super::tune::{BLUR, BOUNCE, CAVE, CHUNK_LEAST, FRICTION, SCUFF, STILL};
use super::{Fling, Landed};

/// What a fleck is, which tells how it flies and lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    /// A drop of a liquid or a speck of dust: stretched by its speed, gone where it lands.
    #[default]
    Drop,
    /// A glowing spark: stretched by its speed, gone where it lands.
    Spark,
    /// A chunk of rock or soil: tumbles, bounces, slides and settles.
    Chunk,
}

/// Returns what `fling` throws: a glowing one is a spark, a wet one a drop, a dry one at least
/// [`CHUNK_LEAST`] across a chunk, a smaller dry one a speck of dust.
pub fn kind(fling: &Fling) -> Kind {
    let glows = fling.colour.iter().any(|c| *c > 1.0);
    match (glows, fling.wet, fling.radius >= CHUNK_LEAST) {
        (true, ..) => Kind::Spark,
        (false, false, true) => Kind::Chunk,
        _ => Kind::Drop,
    }
}

/// Returns the length in metres a drop of `radius` metres flying at `speed` metres per second is
/// drawn: its size plus the way it flies in [`BLUR`] seconds, as the eye sees a falling drop.
pub fn drawn(radius: f32, speed: f32) -> f32 {
    2.0 * radius.max(0.0) + speed.max(0.0) * BLUR
}

/// Returns the plane a fleck thrown from `start` lands on, or nothing for the terrain: the `ground` its
/// thrower names when its point lies more than [`CAVE`] metres under the terrain (`depth` gives how deep
/// a point lies), else a plane through `start` across `up` when `start` itself lies that deep, as a
/// fleck thrown in a cave by a thrower that names no ground.
pub fn floor_for(
    ground: Option<(Vec3, Vec3)>,
    (start, up): (Vec3, Vec3),
    depth: &dyn Fn(Vec3) -> f32,
) -> Option<(Vec3, Vec3)> {
    match ground {
        Some((point, normal)) => (depth(point) > CAVE).then(|| (point, normal.normalize_or(up))),
        None => (depth(start) > CAVE).then_some((start, up)),
    }
}

/// A chunk on the move: where it is, its velocity, whether it bounced already and whether it rests.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Body {
    /// Its middle.
    pub at: Vec3,
    /// Its velocity in metres per second.
    pub velocity: Vec3,
    /// True once it bounced.
    pub bounced: bool,
    /// True once it came to rest.
    pub resting: bool,
}

impl Body {
    /// Returns a chunk at `at` moving at `velocity`, not resting, that `bounced` already or not.
    pub fn moving(at: Vec3, velocity: Vec3, bounced: bool) -> Self {
        Self {
            at,
            velocity,
            bounced,
            resting: false,
        }
    }
}

/// Returns true when a chunk at `velocity` on ground of unit up `normal` under `pull` stops: it is
/// nearly still and its friction holds it against the slope.
fn holds(velocity: Vec3, normal: Vec3, pull: Vec3) -> bool {
    let press = -pull.dot(normal);
    let slide = (pull + normal * press).length();
    velocity.length() < STILL && press > 0.0 && slide <= FRICTION * press
}

/// Returns `body` of `radius` metres after it met ground `clear` metres under its middle, of unit up
/// `normal`, under `pull` over `dt` seconds: out of the ground; the first time it strikes it hard, a
/// bounce of [`BOUNCE`] with a scuff along; after that a slide whose friction slows it, and a rest once
/// it holds. A body clear of the ground is left as it is.
pub fn meet(
    mut body: Body,
    (clear, normal): (f32, Vec3),
    (pull, radius, dt): (Vec3, f32, f32),
) -> Body {
    if clear >= radius || body.resting {
        return body;
    }
    body.at += normal * (radius - clear);
    let into = body.velocity.dot(normal);
    let along = body.velocity - normal * into;
    if !body.bounced && into < -STILL {
        body.bounced = true;
        body.velocity = along * (1.0 - SCUFF) - normal * into * BOUNCE;
        return body;
    }
    let press = (-pull.dot(normal)).max(0.0);
    let speed = along.length();
    let slowed = (speed - FRICTION * press * dt).max(0.0);
    body.velocity = along * (slowed / speed.max(1e-6));
    if holds(body.velocity, normal, pull) {
        body.velocity = Vec3::ZERO;
        body.resting = true;
    }
    body
}

/// Returns the [`Landed`] `fleck` sends where it lands at `at` flying at `velocity`.
pub(super) fn landing(fleck: &Fleck, at: Vec3, velocity: Vec3) -> Landed {
    Landed {
        at,
        radius: fleck.radius,
        tag: fleck.tag,
        heading: velocity.normalize_or_zero(),
    }
}
