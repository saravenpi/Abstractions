//! The flowers of the ground cover, built by rule: a stem that bows to one side, two leaves at its foot in the
//! shape of its species, petals in whorls round the top of the stem, and a centre disc.
//!
//! Every flower is [`FLOWER_TRIS`] triangles, as many as the three fans it was before, so the triangle budget
//! of the ground cover places the same plants. The rule of a species shares the ten triangles of its head
//! between its petals and its centre: four cupped petals seen from both sides, eight rays, or two whorls
//! leave a small flat centre; five or six petals leave a dome.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::world::propmesh::FLOWER;
use crate::world::scatter::Placement;
use crate::world::shapes::{FlatMesh, shade};

/// Triangles of one flower: four of stem, four of leaves and ten of head.
pub const FLOWER_TRIS: usize = 18;

/// Triangles of the head of a flower, shared between its petals and its centre.
const HEAD_TRIS: u32 = 10;

/// sRGB of the stem and the leaves.
const STEM: [f32; 3] = [0.25, 0.5, 0.2];

/// Height of the head above the ground in metres, at scale 1.
const TALL: f32 = 0.4;

/// The rule of one species: the sRGB of its petals and of its centre; its petals per whorl, its whorls,
/// whether a petal shows both faces and whether it ends blunt; the reach, the width and the rise at the tip
/// of a petal in metres; and the length, the width and the share of its length where it is widest of a leaf.
type Rule = (
    [f32; 3],
    [f32; 3],
    (u32, u32, bool, bool),
    [f32; 3],
    [f32; 3],
);

/// The rules of the flowers, in [`crate::world::propmesh::Plant`] order from the poppy to the orchid.
#[rustfmt::skip]
const RULES: [Rule; 6] = [
    ([0.88, 0.12, 0.1], [0.1, 0.07, 0.07], (4, 1, true, true), [0.11, 0.13, 0.05], [0.2, 0.06, 0.35]),
    ([0.97, 0.97, 0.95], [0.97, 0.8, 0.15], (8, 1, false, true), [0.12, 0.035, -0.01], [0.12, 0.07, 0.7]),
    ([0.98, 0.82, 0.12], [0.9, 0.55, 0.1], (5, 1, false, true), [0.085, 0.085, 0.02], [0.13, 0.11, 0.45]),
    ([0.35, 0.45, 0.95], [0.9, 0.9, 0.5], (5, 1, false, false), [0.1, 0.05, -0.05], [0.24, 0.035, 0.5]),
    ([0.97, 0.55, 0.7], [0.98, 0.85, 0.3], (5, 1, false, true), [0.1, 0.07, 0.0], [0.18, 0.03, 0.5]),
    ([0.9, 0.25, 0.7], [1.0, 0.75, 0.2], (3, 2, false, false), [0.13, 0.07, -0.02], [0.2, 0.09, 0.6]),
];

/// Adds the triangle `corners` to `m`, wound so that it faces up.
fn up(m: &mut FlatMesh, [a, b, c]: [Vec3; 3], color: [f32; 4]) {
    if (b - a).cross(c - a).y < 0.0 {
        m.tri(a, c, b, color);
    } else {
        m.tri(a, b, c, color);
    }
}

/// Adds the triangle `corners` to `m`, seen from both sides.
fn both(m: &mut FlatMesh, [a, b, c]: [Vec3; 3], color: [f32; 4]) {
    m.tri(a, b, c, color);
    m.tri(b, a, c, color);
}

/// Adds the stem of flower `p` to `m`, its top moved by `bow` and its middle by a quarter of it, so it
/// curves, and returns its top.
fn stem(m: &mut FlatMesh, p: &Placement, bow: Vec3, color: [f32; 4]) -> Vec3 {
    let s = p.scale;
    let side = Vec3::new(p.yaw.cos(), 0.0, p.yaw.sin()) * 0.025 * s;
    let top = p.pos + Vec3::Y * TALL * s + bow;
    let knee = p.pos + Vec3::Y * TALL * 0.5 * s + bow * 0.25 + side * 0.6;
    both(m, [p.pos - side, p.pos + side, knee], color);
    both(m, [p.pos - side, knee, top], color);
    top
}

/// Adds the two leaves at the foot of flower `p` to `m`, each `length` long and `width` wide where it is
/// widest, at the share `widest` of its length, rising a little and lying back down.
fn leaves(m: &mut FlatMesh, p: &Placement, [length, width, widest]: [f32; 3], color: [f32; 4]) {
    let s = p.scale;
    for turn in [1.0, 3.4] {
        let a = p.yaw + turn;
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-a.sin(), 0.0, a.cos()) * width * 0.5 * s;
        let belly = p.pos + dir * length * widest * s + Vec3::Y * 0.06 * s;
        let tip = p.pos + dir * length * s + Vec3::Y * 0.03 * s;
        up(m, [p.pos, belly - side, belly + side], color);
        up(m, [belly - side, tip, belly + side], color);
    }
}

/// Adds the petals of `rule` round `at` to `m` at scale `s`, the first at `yaw`: each whorl is turned half a
/// petal from the one under it, stands a little higher and reaches less far. A blunt petal widens from the
/// centre to its end; a pointed one narrows from the centre to its tip.
fn petals(m: &mut FlatMesh, (at, yaw, s): (Vec3, f32, f32), rule: &Rule, color: [f32; 4]) {
    let ((count, whorls, twice, blunt), [reach, width, rise]) = (rule.2, rule.3);
    for n in 0..count * whorls {
        let (k, whorl) = ((n % count) as f32, (n / count) as f32);
        let a = yaw + (k + 0.5 * whorl) / count as f32 * TAU;
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-a.sin(), 0.0, a.cos()) * width * 0.5 * s;
        let heart = at + Vec3::Y * 0.03 * whorl * s;
        let tip = heart + (dir * reach * (1.0 - 0.3 * whorl) + Vec3::Y * rise) * s;
        let petal = match blunt {
            true => [heart, tip - side, tip + side],
            false => [heart - side, heart + side, tip],
        };
        match twice {
            true => both(m, petal, color),
            false => up(m, petal, color),
        }
    }
}

/// Adds the centre of a flower to `m` round `at`, `radius` metres wide, in `sides` triangles: a dome of
/// three sides or more, or a flat diamond of two.
fn centre(m: &mut FlatMesh, at: Vec3, (sides, radius): (u32, f32), color: [f32; 4]) {
    let rim = |i: u32, of: u32| {
        let a = i as f32 / of as f32 * TAU;
        at + Vec3::new(a.cos(), 0.0, a.sin()) * radius
    };
    if sides == 2 {
        up(m, [rim(0, 4), rim(1, 4), rim(2, 4)], color);
        up(m, [rim(2, 4), rim(3, 4), rim(0, 4)], color);
        return;
    }
    let top = at + Vec3::Y * radius * 0.6;
    for i in 0..sides {
        up(m, [rim(i, sides), rim(i + 1, sides), top], color);
    }
}

/// Returns how many triangles the centre of the flower of `rule` has: those of the head its petals leave.
fn spare(rule: &Rule) -> u32 {
    let (count, whorls, twice, _) = rule.2;
    HEAD_TRIS.saturating_sub(count * whorls * (1 + u32::from(twice)))
}

/// Adds flower `p`, number `i` of its chunk, to `m` in chunk space, lit by `tone`. Its stem bows to a side
/// and by an amount that follow its number and its turn.
pub fn flower(m: &mut FlatMesh, i: usize, p: &Placement, tone: f32) {
    let rule = &RULES[(p.plant as usize).saturating_sub(FLOWER) % RULES.len()];
    let s = p.scale;
    let a = p.yaw * 3.0 + i as f32 * 2.4;
    let bow = Vec3::new(a.cos(), 0.0, a.sin()) * (0.03 + 0.03 * (i % 3) as f32) * s;
    let green = shade(STEM, tone);
    let top = stem(m, p, bow, green);
    leaves(m, p, rule.4, green);
    petals(m, (top, p.yaw, s), rule, shade(rule.0, tone));
    let disc = (spare(rule), 0.22 * rule.3[0] * s);
    centre(m, top + Vec3::Y * 0.012 * s, disc, shade(rule.1, tone));
}

#[cfg(test)]
#[path = "tests_flower.rs"]
mod tests;
