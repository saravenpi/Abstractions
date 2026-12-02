//! The shrub and the rosette. A shrub is many thin stems that splay from the ground and fork once, under a
//! low dome of leaves. A rosette is a spiral of straps round a heart: the young ones stand up in the middle,
//! the old ones lie out and arch over, and its flowers climb a spike.

use bevy::prelude::*;

use super::bloom::dress;
use super::broad::GOLDEN;
use super::grower::Grower;
use super::pipe::{Card, Pipe, Skin, ball, card, tube};
use super::trunk::BURIED;
use crate::world::propmesh::cover::Leaf;

/// Radius in metres of the crown of a rosette that neither stores water nor stands on a trunk: the bud at
/// the ground its straps unfurl from, under the ground but for its top.
const CROWN: f32 = 0.05;

/// Adds stem number `s` of the shrub `g` with its fork and its leaves, and returns the tip of its fork,
/// where a flower opens, and the direction it opens in.
fn shoot(g: &mut Grower, s: u32) -> (Vec3, Vec3) {
    let r = g.recipe;
    let out = Grower::round(s as f32 * GOLDEN + 0.3 * g.rand(s + 3), 0.0);
    let length = r.height * (0.8 + 0.3 * g.unit(s + 13));
    let foot = out * 0.05 - Vec3::Y * 0.15;
    let mid = foot + out * r.reach * 0.3 + Vec3::Y * (0.15 + length * 0.55);
    let tip = foot + out * r.reach * 0.75 + Vec3::Y * (0.15 + length * 0.95);
    g.limb(&[foot, mid, tip], (r.girth, r.girth * 0.35), 5);
    let side = out.cross(Vec3::Y) * if s.is_multiple_of(2) { 1.0 } else { -1.0 };
    let fork = mid + (out * 0.4 + side * 0.7 + Vec3::Y * 0.6).normalize() * length * 0.45;
    g.limb(&[mid, fork], (r.girth * 0.5, r.girth * 0.25), 4);
    let count = 3 + r.layers;
    g.tuft(mid, out + Vec3::Y, (s * 3, count));
    g.tuft(tip, out + Vec3::Y, (s * 3 + 1, count));
    g.tuft(fork, side + Vec3::Y, (s * 3 + 2, count));
    (fork, (side + Vec3::Y * 2.0).normalize())
}

/// Builds a shrub: two more stems than its species forks, with berries or flowers on its side shoots.
pub fn shrub(g: &mut Grower) {
    g.heart = Vec3::Y * g.recipe.height * 0.3;
    let spots: Vec<(Vec3, Vec3)> = (0..g.recipe.arms + 2).map(|s| shoot(g, s)).collect();
    dress(g, &spots, 0.11);
}

/// Adds strap number `k` of `count` of the rosette `g` from its heart `heart`.
fn strap(g: &mut Grower, heart: Vec3, (k, count): (u32, u32)) {
    let r = g.recipe;
    let tier = (k as f32 + 0.5) / count as f32;
    let pitch = 1.35 - 1.15 * tier - 0.25 * r.droop;
    let out = Grower::round(k as f32 * GOLDEN, 0.0);
    let length = r.reach.hypot(r.height) * (0.5 + 0.5 * tier);
    let leaf = Card {
        from: heart,
        along: (out * pitch.cos() + Vec3::Y * pitch.sin()) * length,
        side: out.cross(Vec3::Y) * r.leaf_size * 0.5,
        bend: Vec3::NEG_Y * length * (0.1 + 0.5 * r.droop) * tier,
        leaf: Leaf::Blade,
        colour: g.tint(k, heart + out * length * tier),
        puff: heart - Vec3::Y * 0.3,
        rows: 3,
    };
    card(&mut g.leaf, &leaf);
}

/// Returns the heart of the rosette `g`: just under the ground, or inside the top of the short leaning trunk
/// it builds when its recipe has a bole. A low cone closes the trunk over the heart, so the straps grow out
/// of wood and not out of a hole.
fn heart(g: &mut Grower) -> Vec3 {
    if g.recipe.bole <= 0.0 {
        return Vec3::NEG_Y * 0.06;
    }
    let top = g.recipe.axis * g.recipe.bole + Vec3::Y * 0.1;
    let foot = Vec3::NEG_Y * BURIED * 0.6;
    let lean = (top - foot).normalize_or(Vec3::Y);
    let pipe = Pipe {
        path: &[foot, foot.lerp(top, 0.5), top, top + lean * 0.04],
        radii: &[0.1, 0.0875, 0.075, 0.004],
        sides: 8,
        skin: Skin::Bark(g.recipe.bark),
        colour: g.recipe.stem,
        ribs: (0, 0.0, 0),
    };
    tube(&mut g.wood, &pipe);
    top
}

/// Adds the body the straps of the rosette `g` grow from at `heart`: a swollen heart where it stores water,
/// or the small crown of a rosette that stores none and has no trunk. A rosette so always has wood, and the
/// near wood of a chunk that grows nothing else is never an empty mesh.
fn core(g: &mut Grower, heart: Vec3) {
    let r = g.recipe;
    let body = r.leaves.unwrap_or(r.stem);
    if r.girth > 0.0 {
        let middle = heart + Vec3::Y * r.girth * 0.5;
        ball(&mut g.wood, middle, (r.girth, Vec3::Y), body);
    } else if g.wood.tris() == 0 {
        ball(&mut g.wood, heart, (CROWN, Vec3::Y), body);
    }
}

/// Builds a rosette: its straps, the body they grow from, and a flower spike with flowers up its top third
/// while it flowers or fruits.
pub fn rosette(g: &mut Grower) {
    let r = g.recipe;
    let heart = heart(g);
    g.heart = heart;
    for k in 0..r.arms {
        strap(g, heart, (k, r.arms));
    }
    core(g, heart);
    if r.flowers.is_none() && r.fruit.is_none() {
        return;
    }
    let head = heart + Vec3::new(0.05 * g.rand(2), 1.3 * r.height / 0.75, 0.05 * g.rand(3));
    g.limb(&[heart, heart.lerp(head, 0.5), head], (0.035, 0.02), 5);
    let spots = [0.0, 0.15, 0.3].map(|t| (head.lerp(heart, t), Grower::round(t * 20.0, 0.4)));
    dress(g, &spots, 0.12);
}
