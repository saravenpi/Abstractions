//! The stalk and cap: a smooth leaning stalk under round caps, one per canopy layer, with shorter stalks
//! splayed beside it. A cap is turned like a bowl upside down: a hollow underside, a rim and a dome.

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
/// splayed beside it, and returns its top and its radius there.
fn shoot(g: &mut Grower, s: u32) -> (Vec3, f32) {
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
    (top, girth * 0.75)
}

/// Builds a stalk and cap: the leading stalk under one cap per layer, each smaller than the one under it, a
/// cap on every other stalk, flowers on the rims and fruit beneath.
pub fn stalk(g: &mut Grower) {
    let r = g.recipe;
    g.heart = Vec3::Y * r.height;
    let mut spots = Vec::new();
    for s in 0..r.arms.max(1) {
        let (top, neck) = shoot(g, s);
        let up = (top - Vec3::NEG_Y * BURIED).normalize_or(Vec3::Y);
        let tiers = if s == 0 { r.layers } else { 1 };
        for t in 0..tiers {
            let wide = r.reach * (1.0 - 0.19 * t as f32) * if s == 0 { 1.0 } else { 0.7 };
            let at = top - up * 0.75 * t as f32 - Vec3::Y * 0.5 * r.bole * r.droop;
            cap(g, at, up, (wide, r.bole, neck));
            let rim = Grower::round(g.rand(s * 4 + t + 20) * 3.0, 0.0) * wide * 0.85;
            spots.push((at + rim, (rim.normalize_or(Vec3::Y) + Vec3::Y).normalize()));
        }
    }
    dress(g, &spots, 0.14);
}
