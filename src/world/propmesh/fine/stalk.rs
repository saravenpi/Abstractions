//! The stalk and cap: a smooth leaning stalk under round caps, one per canopy layer, with shorter stalks
//! splayed beside it. A cap is turned like a bowl upside down: a hollow underside, a rim and a dome. Every
//! cap is threaded on its stalk, and its flower opens on its rim.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::bloom::dress;
use super::grower::Grower;
use super::pipe::{Pipe, Skin, tube};
use super::trunk::{BURIED, ROUND};

/// Corners round a cap.
const RIM: usize = 16;

/// Adds a cap of radius `wide` and height `tall` to `g`, its rim at `at`, its top along `up`, round a stalk
/// of radius `neck`.
fn cap(g: &mut Grower, at: Vec3, up: Vec3, (wide, tall, neck): (f32, f32, f32)) {
    let dome = [0.0, 0.25, 0.5, 0.75, 0.97].map(|t: f32| (t * FRAC_PI_2).sin_cos());
    let mut path = vec![at - up * tall * 0.3, at - up * tall * 0.08];
    let mut radii = vec![neck, wide * 0.8];
    for (sin, cos) in dome {
        path.push(at + up * tall * sin);
        radii.push(wide * cos);
    }
    let pipe = Pipe {
        path: &path,
        radii: &radii,
        sides: RIM,
        skin: Skin::Bark(g.recipe.bark),
        colour: g.recipe.leaves.unwrap_or(g.recipe.stem),
        ribs: (0, 0.0, 0),
    };
    tube(&mut g.wood, &pipe);
}

/// Adds stalk number `s` of `g`: the leading one upright and full height, the others shorter, thinner and
/// splayed beside it, and returns the middles of its rings and its radius at its top.
fn shoot(g: &mut Grower, s: u32) -> ([Vec3; 4], f32) {
    let r = g.recipe;
    let lead = s == 0;
    let side = Grower::round(s as f32 * 2.6 + g.rand(s + 44), 0.0) * 0.9 * r.girth;
    let side = if lead { Vec3::ZERO } else { side };
    let up = (r.axis + side * 0.6).normalize();
    let tall = if lead {
        r.height
    } else {
        1.4 + 0.8 * g.rand(s + 40).abs()
    };
    let girth = r.girth * if lead { 1.0 } else { 0.6 };
    let foot = Vec3::NEG_Y * BURIED + side;
    let top = foot + up * (tall + BURIED);
    let bow = Vec3::new(g.rand(s + 61), 0.0, g.rand(s + 62)) * 0.05 * tall;
    let path = [
        foot,
        foot.lerp(top, 0.33) + bow,
        foot.lerp(top, 0.66) + bow,
        top,
    ];
    g.limb(&path, (girth, girth * 0.75), ROUND);
    (path, girth * 0.75)
}

/// Returns the middle of the stalk whose rings are `path`, about `down` metres under its top, and the unit
/// direction the stalk grows in there: where a cap sits on the stalk itself, however it leans and bows.
fn seat(path: &[Vec3; 4], down: f32) -> (Vec3, Vec3) {
    let share = 1.0 - down / path[0].distance(path[3]).max(1e-3);
    let f = share.clamp(0.0, 1.0) * 3.0;
    let i = (f as usize).min(2);
    let up = (path[i + 1] - path[i]).normalize_or(Vec3::Y);
    (path[i].lerp(path[i + 1], f - i as f32), up)
}

/// Builds a stalk and cap: the leading stalk under one cap per layer, each smaller than the one under it, a
/// cap on every other stalk, a flower on the rim of each cap and a fruit that hangs from the same spot.
pub fn stalk(g: &mut Grower) {
    let r = g.recipe;
    g.heart = Vec3::Y * r.height;
    let mut spots = Vec::new();
    for s in 0..r.arms.max(1) {
        let (path, neck) = shoot(g, s);
        let tiers = if s == 0 { r.layers } else { 1 };
        for t in 0..tiers {
            let wide = r.reach * (1.0 - 0.19 * t as f32) * if s == 0 { 1.0 } else { 0.7 };
            let (at, up) = seat(&path, 0.75 * t as f32 + 0.5 * r.bole * r.droop);
            cap(g, at, up, (wide, r.bole, neck));
            let (turn, (u, v)) = (g.rand(s * 4 + t + 20) * 3.0, up.any_orthonormal_pair());
            let rim = (u * turn.cos() + v * turn.sin()) * wide * 0.98;
            spots.push((at + rim, (rim.normalize_or(Vec3::Y) + up).normalize()));
        }
    }
    dress(g, &spots, 0.14);
}
