//! The conifer: one straight leader to the very top, with whorls of branches all the way up it, long and
//! hanging low down, short and rising near the top, each a flat bough of needles. Snow lies on every other
//! bough of a snow pine.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::bloom::dress;
use super::broad::GOLDEN;
use super::crown::spire;
use super::grower::Grower;
use super::pipe::{Card, card};
use super::trunk::{at, trunk};
use crate::world::propmesh::cover::Leaf;
use crate::world::propmesh::tune::{DENSE, OPEN};

/// Branches in one whorl.
const WHORL: u32 = 5;

/// Lays the needle cards of branch number `n` of `g` from `from`, a point on its wood, towards `tip` and
/// a fifth past it: one flat, one rolled about the branch, and under a dense crown a third rolled the other
/// way, so the bough has depth from every side. A bare tree grows none.
fn needles(g: &mut Grower, (from, tip): (Vec3, Vec3), heart: Vec3, n: u32) {
    if g.recipe.leaves.is_none() {
        return;
    }
    let along = tip - from;
    let flat = along.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = flat.cross(along).normalize_or(Vec3::Y);
    let wide = along.length() * 0.5 * Leaf::Needles.aspect();
    let cards = 2 + usize::from(g.recipe.mass >= DENSE);
    let sides = [flat, flat * 0.5 + up * 0.87, flat * 0.5 - up * 0.87];
    for (k, side) in sides.into_iter().take(cards).enumerate() {
        let i = n * 3 + k as u32;
        let bough = Card {
            from,
            along: along * 1.2,
            side: side * wide,
            bend: Vec3::NEG_Y * along.length() * (0.08 + 0.2 * g.recipe.droop),
            leaf: Leaf::Needles,
            colour: g.tint(i, tip),
            puff: heart,
            rows: 2,
        };
        card(&mut g.leaf, &bough);
    }
}

/// Adds branch `b` of whorl `w` of `g` from `from` on the trunk, `length` metres long, at the share `share`
/// of the height of the tree, and returns its tip.
fn branch(g: &mut Grower, from: Vec3, (w, b): (u32, u32), (length, share): (f32, f32)) -> Vec3 {
    let n = w * WHORL + b;
    let turn = (b as f32 / WHORL as f32) * TAU + w as f32 * GOLDEN + 0.3 * g.rand(n + 20);
    let pitch = 0.75 * share - 0.3 - 0.35 * g.recipe.droop;
    let out = Grower::round(turn, pitch);
    let mid = from + out * length * 0.5 - Vec3::Y * length * 0.04;
    let tip = from + out * length + Vec3::Y * length * 0.1;
    g.limb(&[from, mid, tip], (0.018 + 0.02 * (1.0 - share), 0.006), 4);
    needles(g, (from.lerp(mid, 0.24), tip), from, n);
    tip
}

/// Builds a conifer: the leader, then whorl after whorl from the top of its bare bole, two more per canopy
/// layer, two more again and a dark spire round the leader where its crown is not open, one fewer when young
/// and the lowest shed when old, and cones for fruit on the upper branches.
pub fn conifer(g: &mut Grower) {
    let r = g.recipe;
    let path = trunk(g, r.height, 0.012);
    g.heart = Vec3::Y * r.height * 0.5;
    let full = 2 * u32::from(r.mass >= OPEN);
    let whorls = 5 + full + 2 * r.layers - u32::from(r.age == 0);
    let low = r.bole + if r.age == 2 { 0.08 } else { 0.0 };
    let mut spots = Vec::new();
    for w in 0..whorls {
        let share = low + (0.96 - low) * w as f32 / (whorls - 1) as f32;
        let length = r.reach * (1.0 - share).powf(0.8) + 0.12;
        for b in 0..WHORL {
            let tip = branch(g, at(&path, share), (w, b), (length, share));
            if w > whorls / 2 && b == 0 {
                spots.push((tip, Vec3::Y));
            }
        }
    }
    spire(g, &path, low);
    let top = at(&path, 1.0);
    needles(g, (at(&path, 0.9), top + r.axis * 0.15), top - r.axis, 9000);
    dress(g, &spots, 0.14);
}
