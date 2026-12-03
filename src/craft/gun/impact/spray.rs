//! What an impact throws: the flecks of the surface struck, bounced off it, and the dust or the
//! splash it raises. Nothing here reads the world: the same impact throws the same flecks.

use bevy::prelude::*;

use super::tune::{
    CHIPS, DIRT, DROPS, DUST, FOAM, NONE, OFF, ROCK_SPARKS, SAWDUST, SPARKS, SPLASH, SPLINTERS,
    SPURT, Throw, WOOD_DUST,
};
use super::{Impact, Struck};
use crate::condition::luck;
use crate::effects::{Fling, Quake, Shock};

/// Returns the two kinds of fleck an impact on `struck` throws.
fn throws(struck: Struck) -> [Throw; 2] {
    match struck {
        Struck::Rock(colour) => [ROCK_SPARKS, Throw { colour, ..CHIPS }],
        Struck::Soil(colour) => [Throw { colour, ..DIRT }, NONE],
        Struck::Wood => [SPLINTERS, NONE],
        Struck::Water => [DROPS, NONE],
        Struck::Flesh(colour) => [Throw { colour, ..SPURT }, NONE],
        Struck::Metal => [SPARKS, NONE],
    }
}

/// Returns the way a round of `impact` bounces off the surface: its way mirrored in the surface.
fn bounce(impact: &Impact) -> Vec3 {
    let n = impact.normal;
    (impact.way - 2.0 * impact.way.dot(n) * n).normalize_or(n)
}

/// Returns fleck `k` of `throw` from `impact`, picked by `key`: off the bounce by up to its spread,
/// leaning out along the normal by its lift.
fn fleck(impact: &Impact, throw: &Throw, key: u32) -> Fling {
    let n = impact.normal;
    let (u, v) = n.any_orthonormal_pair();
    let (rx, ry) = (luck(key) * 2.0 - 1.0, luck(key ^ 0x7f4a_7c15) * 2.0 - 1.0);
    let lean = bounce(impact) + (u * rx + v * ry) * throw.spread + n * throw.lift;
    let mut dir = lean.normalize_or(n);
    if dir.dot(n) < 0.0 {
        dir -= 2.0 * dir.dot(n) * n;
    }
    Fling {
        at: impact.at + n * OFF,
        velocity: dir * throw.speed * (0.6 + 0.8 * luck(key ^ 0x51ed)),
        radius: throw.radius,
        colour: throw.colour,
        wet: throw.wet,
        tag: None,
        ground: None,
    }
}

/// Returns the flecks `impact` throws, picked by `seed`: all start at the point struck, just off the
/// surface, and fly out of it.
pub fn flecks(impact: &Impact, seed: u32) -> impl Iterator<Item = Fling> {
    let impact = *impact;
    throws(impact.struck)
        .into_iter()
        .enumerate()
        .flat_map(move |(n, throw)| {
            (0..throw.count).map(move |k| {
                let key = seed ^ (k + 16 * n as u32).wrapping_mul(0x9e37_79b9);
                fleck(&impact, &throw, key)
            })
        })
}

/// Returns the dust `impact` raises from rock, soil or wood, or the splash it raises from water, on
/// the surface struck: an animal and metal raise none. It is drawn as a [`Quake`] on the canvas of
/// the marks of a fight; this is the one place a soft lit puff of `crate::effects` takes its place.
pub fn dust(impact: &Impact) -> Option<Quake> {
    let (colour, size, shock) = match impact.struck {
        Struck::Rock(colour) | Struck::Soil(colour) => (colour, DUST, Shock::Step),
        Struck::Wood => (SAWDUST, WOOD_DUST, Shock::Step),
        Struck::Water => (FOAM, SPLASH, Shock::Splash),
        Struck::Flesh(_) | Struck::Metal => return None,
    };
    Some(Quake {
        at: impact.at,
        up: impact.normal,
        size,
        colour,
        shock,
        ground: None,
    })
}
