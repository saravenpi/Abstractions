//! The palm and the cane. A palm is a bare ringed trunk that curves to one side under one tuft of fronds:
//! the young ones stand up in the middle, the old ones arch out and hang. A cane plant is a clump of thin
//! jointed canes that arch outwards, with small blades at their upper joints.

use bevy::prelude::*;

use super::bloom::dress;
use super::broad::GOLDEN;
use super::grower::Grower;
use super::pipe::{Card, Pipe, Skin, ball, card, tube};
use super::trunk::{BURIED, ROUND};
use crate::world::propmesh::cover::Leaf;

/// Spans along a palm trunk and along a cane.
const SPANS: usize = 7;

/// Adds the trunk of the palm `g`, `tall` metres high, curving towards a seeded side, thicker at its foot,
/// and returns its top.
fn bole(g: &mut Grower, tall: f32) -> Vec3 {
    let lean = Grower::round(g.rand(21) * 3.0, 0.0) * tall * 0.28;
    let share = |i: usize| i as f32 / SPANS as f32;
    let path: Vec<Vec3> = (0..=SPANS)
        .map(|i| {
            Vec3::NEG_Y * BURIED + Vec3::Y * (tall + BURIED) * share(i) + lean * share(i).powi(2)
        })
        .collect();
    let radii: Vec<f32> = (0..=SPANS)
        .map(|i| {
            g.recipe.girth * (1.0 + 0.35 * (1.0 - 4.0 * share(i)).max(0.0)) * (1.0 - 0.3 * share(i))
        })
        .collect();
    let pipe = Pipe {
        path: &path,
        radii: &radii,
        sides: ROUND,
        skin: Skin::Bark(g.recipe.bark),
        colour: g.recipe.stem,
        ribs: (0, 0.0, 0),
    };
    tube(&mut g.wood, &pipe);
    path[SPANS]
}

/// Adds frond number `k` of `count` of the palm `g` from its top `top`.
fn frond(g: &mut Grower, top: Vec3, (k, count): (u32, u32)) {
    let tier = k as f32 / count as f32;
    let pitch = 1.1 - 1.6 * tier - 0.3 * g.recipe.droop;
    let out = Grower::round(k as f32 * GOLDEN + 0.2 * g.rand(k + 50), 0.0);
    let dir = out * pitch.cos() + Vec3::Y * pitch.sin();
    let length = g.recipe.leaf_size * (0.8 + 0.25 * g.unit(k + 60));
    let leaf = Card {
        from: top,
        along: dir * length,
        side: out.cross(Vec3::Y) * length * 0.5 * Leaf::Frond.aspect(),
        bend: Vec3::NEG_Y * length * (0.3 + 0.55 * tier),
        leaf: Leaf::Frond,
        colour: g.tint(k, top + dir * length * tier),
        puff: top - Vec3::Y * 0.6,
        rows: 4,
    };
    card(&mut g.leaf, &leaf);
}

/// Builds a palm: its trunk, a boss where the fronds meet, the fronds, up to eight more under a dense crown,
/// and its fruit hung from the side of the boss.
pub fn palm(g: &mut Grower) {
    let r = g.recipe;
    let top = bole(g, r.height * r.bole);
    g.heart = top;
    ball(&mut g.wood, top, (r.girth * 0.95, Vec3::Y), r.stem);
    let count = 8 + 2 * r.layers + (8.0 * r.mass).round() as u32;
    for k in 0..count {
        frond(g, top, (k, count));
    }
    let hung: Vec<(Vec3, Vec3)> = (0..3)
        .map(|k| top + Grower::round(k as f32 * 2.1, 0.0) * r.girth * 0.95)
        .map(|at| (at, Vec3::NEG_Y))
        .collect();
    dress(g, &hung, 0.4);
}

/// Adds cane number `c` of the clump `g`, with two blades at each of its upper joints.
fn cane(g: &mut Grower, c: u32) {
    let r = g.recipe;
    let out = Grower::round(c as f32 * GOLDEN, 0.0);
    let foot = out * r.reach * 0.7 * g.unit(c + 5) - Vec3::Y * BURIED;
    let tall = r.height * (0.7 + 0.3 * g.unit(c + 15));
    let at = |t: f32| foot + Vec3::Y * (tall + BURIED) * t + out * tall * 0.14 * t * t;
    let path: Vec<Vec3> = (0..=SPANS).map(|i| at(i as f32 / SPANS as f32)).collect();
    g.limb(&path, (r.girth * 0.55, r.girth * 0.2), 7);
    for joint in 0..5 {
        let from = at(0.5 + 0.1 * joint as f32);
        for s in 0..2 {
            let n = c * 16 + joint * 2 + s;
            let dir = Grower::round(g.rand(n + 30) * 3.0, 0.5 - 0.6 * g.rand(n + 70).abs());
            g.spray(from, dir, (n, r.leaf_size * (0.8 + 0.4 * g.unit(n))));
        }
    }
}

/// Builds a cane plant: a clump of canes, two more than its species forks.
pub fn canes(g: &mut Grower) {
    g.heart = Vec3::Y * g.recipe.height * 0.75;
    for c in 0..g.recipe.arms + 2 {
        cane(g, c);
    }
}
