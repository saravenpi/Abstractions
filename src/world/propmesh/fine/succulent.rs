//! The succulents: the column, a ribbed stem with a domed top and arms that leave it level and turn up, and
//! the barrel, a ribbed ball. Their flowers open on their tops.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::bloom::dress;
use super::grower::Grower;
use super::pipe::{Pipe, Skin, tube};
use super::trunk::BURIED;

/// Ribs round a column and their depth as a share of its radius.
const RIBS: (u32, f32) = (11, 0.09);

/// Ribs round a barrel and their depth as a share of its radius.
const PLEATS: (u32, f32) = (14, 0.1);

/// Adds a ribbed stem of `girth` metres through `path` to `g`, closed by a dome past its last point, and
/// returns the top of the dome.
fn stem(g: &mut Grower, path: &[Vec3], girth: f32) -> Vec3 {
    let last = path.len() - 1;
    let end = (path[last] - path[last - 1]).normalize_or(Vec3::Y);
    let dome = [0.35, 0.7, 0.95].map(|t: f32| (t * FRAC_PI_2).sin_cos());
    let mut rings = path.to_vec();
    let mut radii = vec![girth; path.len()];
    for (sin, cos) in dome {
        rings.push(path[last] + end * girth * sin);
        radii.push(girth * cos);
    }
    let pipe = Pipe {
        path: &rings,
        radii: &radii,
        sides: 2 * RIBS.0 as usize,
        skin: Skin::Bark(g.recipe.bark),
        colour: g.recipe.stem,
        ribs: (RIBS.0, RIBS.1, 0),
    };
    tube(&mut g.wood, &pipe);
    path[last] + end * girth
}

/// Builds a column: the main stem, then arms by turns on both sides, each level at first, then upright.
pub fn column(g: &mut Grower) {
    let r = g.recipe;
    let foot = Vec3::NEG_Y * BURIED;
    let top = stem(
        g,
        &[foot, Vec3::Y * r.height * 0.5, Vec3::Y * r.height],
        r.girth,
    );
    let mut spots = vec![(top, Vec3::Y)];
    for a in 0..r.arms.min(3) {
        let out = Grower::round(a as f32 * 2.6 + g.rand(a + 7), 0.0);
        let from = Vec3::Y * r.height * (0.42 + 0.14 * a as f32) + out * r.girth * 0.5;
        let (far, tall) = (
            r.reach * (0.85 + 0.15 * g.rand(a + 17)),
            r.height * (0.3 - 0.05 * a as f32),
        );
        let elbow = [
            from,
            from + out * far * 0.6,
            from + out * far * 0.92 + Vec3::Y * far * 0.12,
            from + out * far + Vec3::Y * far * 0.4,
            from + out * far + Vec3::Y * (far * 0.4 + tall),
        ];
        spots.push((stem(g, &elbow, r.girth * 0.62), Vec3::Y));
    }
    dress(g, &spots, 0.2);
}

/// Builds a barrel: a ribbed ball a little taller than wide, sunk into the ground, with a flower on top.
pub fn barrel(g: &mut Grower) {
    let r = g.recipe;
    let shares = [0.0, 0.12, 0.3, 0.5, 0.7, 0.86, 0.96, 1.0];
    let path = shares.map(|t: f32| Vec3::Y * (r.height * t - 0.05));
    let radii = shares.map(|t: f32| r.girth * (1.0 - (2.0 * t - 1.0).powi(2)).max(0.003).sqrt());
    let pipe = Pipe {
        path: &path,
        radii: &radii,
        sides: 2 * PLEATS.0 as usize,
        skin: Skin::Bark(r.bark),
        colour: r.stem,
        ribs: (PLEATS.0, PLEATS.1, 0),
    };
    tube(&mut g.wood, &pipe);
    dress(g, &[(Vec3::Y * (r.height - 0.04), Vec3::Y)], 0.3);
}
