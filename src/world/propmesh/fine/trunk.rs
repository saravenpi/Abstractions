//! The trunk of a near tree: round, gently swayed, tapering, and flared into root lobes where it meets the
//! ground. It starts half a metre under the ground so that a slope never shows its underside, and a low cone
//! closes its top, so a bough that leaves its top grows out of wood and not out of a hole.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::grower::Grower;
use super::pipe::{Pipe, Skin, tube};

/// Corners round a trunk: enough to read as round from a metre away.
pub const ROUND: usize = 12;

/// Spans along a trunk.
const SPANS: usize = 8;

/// How much closer together the rings stand at the foot, where the flare needs them.
const CROWD: f32 = 1.5;

/// Share of its girth a trunk gains at the ground.
const FLARE: f32 = 0.5;

/// Metres above the ground over which the flare falls to a third.
const FALL: f32 = 0.35;

/// Root lobes round the foot, their depth as a share of the radius and the ring by which they fade out.
const LOBES: (u32, f32, usize) = (5, 0.16, 5);

/// Depth in metres under the ground a trunk starts at.
pub const BURIED: f32 = 0.5;

/// Returns the point at the share `share` of the height of a trunk whose rings are `path`.
pub fn at(path: &[Vec3], share: f32) -> Vec3 {
    let last = path.len().saturating_sub(1);
    let f = share.clamp(0.0, 1.0).powf(1.0 / CROWD) * last as f32;
    let i = (f as usize).min(last.saturating_sub(1));
    path[i].lerp(path[(i + 1).min(last)], f - i as f32)
}

/// Returns the radius in metres of the trunk of `g` at the share `share` of a trunk that ends `tip` thick:
/// it keeps its girth low down and thins towards its top.
pub fn girth_at(g: &Grower, share: f32, tip: f32) -> f32 {
    g.recipe.girth + (tip - g.recipe.girth) * share.clamp(0.0, 1.0).powf(1.5)
}

/// Adds the trunk of `g` along its axis, `tall` metres above the ground and `tip` metres in radius at its
/// top, and returns the middles of its rings. Above the flare its radius is the girth of the recipe, the
/// radius of its collider. One more ring, which the returned path leaves out, closes its top.
pub fn trunk(g: &mut Grower, tall: f32, tip: f32) -> Vec<Vec3> {
    let (axis, length) = (g.recipe.axis, tall + BURIED);
    let sway = Vec3::new(g.rand(11), 0.0, g.rand(12)) * 0.015 * tall;
    let share = |i: usize| (i as f32 / SPANS as f32).powf(CROWD);
    let path: Vec<Vec3> = (0..=SPANS)
        .map(|i| Vec3::NEG_Y * BURIED + axis * length * share(i) + sway * (PI * share(i)).sin())
        .collect();
    let radii: Vec<f32> = (0..=SPANS)
        .map(|i| {
            let above = (path[i].y + 0.1).max(0.0);
            girth_at(g, share(i), tip) * (1.0 + FLARE * (-above / FALL).exp())
        })
        .chain([tip * 0.05])
        .collect();
    let end = (path[SPANS] - path[SPANS - 1]).normalize_or(axis);
    let rings: Vec<Vec3> = path
        .iter()
        .copied()
        .chain([path[SPANS] + end * tip * 0.6])
        .collect();
    let pipe = Pipe {
        path: &rings,
        radii: &radii,
        sides: ROUND,
        skin: Skin::Bark(g.recipe.bark),
        colour: g.recipe.stem,
        ribs: LOBES,
    };
    tube(&mut g.wood, &pipe);
    path
}
