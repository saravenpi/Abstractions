//! The impact of a round: where it stops or strikes, it throws what the surface there is made of.
//! Rock and ore throw sparks, chips and dust, soil a spray of dirt in the colour of the ground,
//! wood splinters, water a splash, an animal a spurt of its blood, metal sparks. The flecks fly in
//! the pool of `crate::effects`; the dust and the splash are drawn on the canvas of the marks of a
//! fight. Every machine shows it, for its own rounds and for the replayed rounds of the others, and
//! the colours of a special round fly over it.

mod read;
mod spray;
pub mod tune;

#[cfg(test)]
mod tests;

use bevy::prelude::*;

pub use read::{flesh, solid};
pub use spray::{dust, flecks};

use super::BulletTracer;
use super::boom::{Boom, spray as load_spray};

/// What a round struck, as its impact shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Struck {
    /// Bare rock, reef, a stone or an ore, of this linear RGB colour.
    Rock([f32; 3]),
    /// Earth, sand or snow, of this linear RGB colour.
    Soil([f32; 3]),
    /// A trunk or a cactus.
    Wood,
    /// The sea, a pond or a river.
    Water,
    /// An animal, whose blood or flesh is of this linear RGB colour.
    Flesh([f32; 3]),
    /// The ship, the base, a robot or anything else built.
    Metal,
}

/// Where a round struck and what.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Impact {
    /// The point struck, in render space.
    pub at: Vec3,
    /// The unit normal of the surface there, facing the round.
    pub normal: Vec3,
    /// The unit way the round flew.
    pub way: Vec3,
    /// What it struck.
    pub struck: Struck,
}

/// Returns the impact `tracer` shows this step: on the body it struck at a point, else on the solid
/// it met at a point with a normal, else none. A round fired on this machine and a round another
/// player fired show it alike.
pub fn ending(
    tracer: &BulletTracer,
    body: Option<(Vec3, Struck)>,
    solid: Option<(Vec3, Vec3, Struck)>,
) -> Option<Impact> {
    let way = tracer.vel.normalize_or(Vec3::NEG_Z);
    let on_body = body.map(|(at, struck)| (at, -way, struck));
    let (at, normal, struck) = on_body.or(solid)?;
    let normal = if normal.dot(way) > 0.0 {
        -normal
    } else {
        normal
    };
    Some(Impact {
        at,
        normal: normal.normalize_or(-way),
        way,
        struck,
    })
}

/// Shows `impact` of `tracer`: its flecks, its dust or its splash, and the flecks of the colour of
/// its load for a special round.
pub fn show(boom: &mut Boom, impact: &Impact, tracer: &BulletTracer) {
    let seed = impact.at.x.to_bits() ^ impact.at.z.to_bits().rotate_left(13);
    for fling in flecks(impact, seed) {
        boom.flings.write(fling);
    }
    if let Some(quake) = dust(impact) {
        boom.quakes.write(quake);
    }
    load_spray(boom, impact.at, tracer);
}
