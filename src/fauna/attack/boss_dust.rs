//! What a heavy body throws up where it meets the ground: clods of dust in the colour of the ground
//! there, a spray where a glob of spit lands, and the thud of the ground. Every fleck is a body of
//! the pool of `crate::effects`: it flies outward, falls under the gravity of the planet and takes a
//! slot that already exists.

use std::f32::consts::TAU;

use bevy::math::DVec3;
use bevy::prelude::*;

use crate::audio::{Body, Impact, Outer};
use crate::effects::Fling;
use crate::world::{Reading, Terrain};

/// Stiffness in gigapascals and mass in kilograms of the patch of soil a foot or a glob lands on, for
/// the sound of it: packed earth, our estimate.
const SOIL: (f32, f32) = (0.05, 400.0);

/// One burst of flecks from a place on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Burst {
    /// Where it starts, in render space.
    pub at: Vec3,
    /// The unit way up there, in render space.
    pub up: Vec3,
    /// Metres per second the fastest fleck leaves at.
    pub speed: f32,
    /// Radius in metres of the largest fleck.
    pub radius: f32,
    /// Linear RGB colour of the flecks.
    pub colour: [f32; 3],
    /// True for a wet burst, which shines.
    pub wet: bool,
}

/// Returns the linear RGB colour of the bare ground of `terrain` under planet position `pos`: the
/// colour the meshes of the world draw there under its ground cover, read from the locale of the place.
/// The colour of its biome alone took the green of a meadow onto the dust of a desert.
pub fn ground_colour(terrain: &Terrain, pos: DVec3) -> [f32; 3] {
    let globe = terrain.globe();
    let dir = pos.normalize_or(DVec3::Y);
    let (height, spot) = globe.glance(dir);
    let shown = globe.locale_colour(Reading::glanced(height, &spot), &globe.locale(dir));
    let lit = LinearRgba::from(Srgba::rgb(shown.x, shown.y, shown.z));
    [lit.red, lit.green, lit.blue]
}

/// Returns how many flecks a burst of `full` flecks throws: a third of them when `calm`, the setting
/// that asks for less motion.
pub fn count(full: usize, calm: bool) -> usize {
    if calm { full / 3 } else { full }
}

/// Returns fleck `i` of the `count` of `burst`: they leave round a ring about its place, outward and
/// up, the sizes and the speeds spread so that no two fly alike.
pub fn fleck(burst: &Burst, (i, count): (usize, usize)) -> Fling {
    let (u, v) = burst.up.any_orthonormal_pair();
    let angle = (i as f32 + 0.5 * (i % 2) as f32) / count.max(1) as f32 * TAU;
    let out = u * angle.cos() + v * angle.sin();
    let rise = 0.6 + 0.3 * (i % 3) as f32;
    let quick = 0.6 + 0.1 * (i * 7 % 5) as f32;
    let radius = burst.radius * (0.5 + 0.25 * (i % 3) as f32);
    Fling {
        at: burst.at + out * 4.0 * radius + burst.up * radius,
        velocity: (out + burst.up * rise).normalize() * burst.speed * quick,
        radius,
        colour: burst.colour,
        wet: burst.wet,
        tag: None,
        ground: None,
    }
}

/// Throws the `count` flecks of `burst`.
pub fn throw(flings: &mut MessageWriter<Fling>, burst: &Burst, count: usize) {
    for i in 0..count {
        flings.write(fleck(burst, (i, count)));
    }
}

/// Returns the sound of a body of `mass` kilograms landing on the ground at `at` with `joules`: wet
/// when `wet`, as a glob of spit is.
pub fn thud(at: Vec3, joules: f32, (mass, wet): (f32, bool)) -> Impact {
    Impact {
        at,
        joules,
        cut: wet,
        outer: Outer::Ground,
        struck: Body {
            stiffness: SOIL.0,
            mass: SOIL.1,
        },
        tool: Body {
            stiffness: SOIL.0,
            mass,
        },
        deflected: false,
    }
}
