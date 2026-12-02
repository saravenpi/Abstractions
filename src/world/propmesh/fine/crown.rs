//! The mass of a dense crown: what makes a tree read as a volume and not as leaves on sticks.
//!
//! A clump is a closed, dark, rounded body of a few facets with leaf cards rooted in it all round, their
//! tips out in the light. The body hides the sky and the far branches behind the leaves, the cards break its
//! outline, and every card takes its normals from the heart of the crown, so the whole crown shades as one
//! round thing: lit on the side of the sun, dark on the other. The body is opaque, so it is drawn before the
//! leaves and hides the cards behind it from the fragment shader. An open crown has no clumps.
//!
//! The clumps of a tree stand where the clumps of its far look stand and are as wide, so the crown keeps its
//! mass and its outline when the near look takes the place of the far one.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::broad::GOLDEN;
use super::grower::Grower;
use super::pipe::{Pipe, Skin, tube};
use crate::world::propmesh::tune::{CARDS, CORE, INNER, OPEN, ROOTED, SHELL};

/// Shares of the way from the bottom to the top of an inner mass at which its rings stand.
const RINGS: [f32; 5] = [0.04, 0.27, 0.5, 0.73, 0.96];

/// Corners round an inner mass.
const SIDES: usize = 7;

/// Returns how full the crown of `g` is past the density an inner mass starts at, from 0 to 1, or nothing
/// for an open or a bare crown.
pub fn fill(g: &Grower) -> Option<f32> {
    let mass = g.recipe.mass;
    (g.recipe.leaves.is_some() && mass >= OPEN).then(|| (mass - OPEN) / (1.0 - OPEN))
}

/// Returns the linear RGB of the inside of the crown of `g`: its leaves in shade.
fn shade(g: &Grower) -> [f32; 3] {
    g.recipe.leaves.unwrap_or(g.recipe.stem).map(|c| c * INNER)
}

/// Adds a closed dark body round `at` to the wood of `g`: `radii` holds its radius across and its radius
/// along the vertical, in metres.
fn body(g: &mut Grower, at: Vec3, radii: Vec2) {
    let path = RINGS.map(|t| at - Vec3::Y * radii.y * (PI * t).cos());
    let girths = RINGS.map(|t| radii.x * (PI * t).sin());
    let pipe = Pipe {
        path: &path,
        radii: &girths,
        sides: SIDES,
        skin: Skin::Plain,
        colour: shade(g),
        ribs: (0, 0.0, 0),
    };
    tube(&mut g.wood, &pipe);
}

/// Adds clump number `i` of the crown of `g` round `at`, `radius` metres wide: its inner mass, flatter where
/// the species stands upright and longer where it droops, as the far clump is, and leaf cards rooted in it
/// all round but underneath, each long enough to stand out of it. An open or a bare crown gets none.
pub fn clump(g: &mut Grower, at: Vec3, (i, radius): (u32, f32)) {
    let Some(fill) = fill(g) else {
        return;
    };
    let r = g.recipe;
    let inner = radius * (SHELL.0 + SHELL.1 * fill);
    let radii = Vec2::new(
        inner * (1.0 - 0.25 * r.droop),
        inner * (0.62 + 0.6 * r.droop),
    );
    body(g, at, radii);
    let count = (CARDS.0 + CARDS.1 * fill + CARDS.2 * (1.0 - r.slim)).round() as u32;
    for j in 0..count {
        let n = 20_000 + i * 64 + j;
        let rise = 1.0 - 1.7 * (j as f32 + 0.5) / count as f32;
        let turn = j as f32 * GOLDEN + g.rand(n + 11);
        let flat = (1.0 - rise * rise).max(0.0).sqrt();
        let out = Vec3::new(flat * turn.cos(), rise, flat * turn.sin());
        let foot = at + out * Vec3::new(radii.x, radii.y, radii.x) * ROOTED;
        let wild = Vec3::new(g.rand(n + 21), g.rand(n + 31), g.rand(n + 41)) * 0.35;
        let size = r.leaf_size.max(0.7 * inner) * (0.85 + 0.3 * g.unit(n + 51));
        g.spray(foot, out + wild, (n, size));
    }
}

/// Adds the inner mass of the conifer `g` round its leader, whose rings are `path`, from the share `low` of
/// its height to its top: a dark spire as wide as [`CORE`] of its branches at each height, so no sky shows
/// between its tiers. An open or a bare crown gets none.
pub fn spire(g: &mut Grower, path: &[Vec3], low: f32) {
    if fill(g).is_none() {
        return;
    }
    let reach = g.recipe.reach;
    let shares = [0.0, 0.08, 0.35, 0.65, 1.0].map(|t: f32| low + (0.97 - low) * t);
    let rings = shares.map(|share| super::trunk::at(path, share));
    let girths = shares.map(|share| (reach * (1.0 - share).powf(0.8) + 0.12) * CORE);
    let pipe = Pipe {
        path: &rings,
        radii: &[girths[0] * 0.1, girths[1], girths[2], girths[3], 0.02],
        sides: SIDES,
        skin: Skin::Plain,
        colour: shade(g),
        ribs: (0, 0.0, 0),
    };
    tube(&mut g.wood, &pipe);
}
