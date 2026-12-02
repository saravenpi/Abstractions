//! The spreading tree and the weeping tree: a bole that forks into boughs by the golden angle, each bough
//! bending up to the light and forking into three branches, each branch carrying tufts of leaves along it
//! and at its tip. A weeping tree hangs strands of leaves from every tip, each on a thin withe; a bare one
//! ends in twigs.

use bevy::prelude::*;

use super::bloom::dress;
use super::crown::clump;
use super::grower::Grower;
use super::recipe::Habit;
use super::trunk::{ROUND, at, girth_at, trunk};
use crate::world::propmesh::tune::DENSE;

/// Radians between one bough and the next round the trunk: the golden angle.
pub const GOLDEN: f32 = 2.399_963;

/// Radius in metres of a bough at its tip and of a branch at its foot.
const BRANCH: f32 = 0.03;

/// Radii in metres of the withe of a strand, at its foot and at its tip.
const WITHE: (f32, f32) = (0.008, 0.004);

/// Returns the path of bough number `k` of `g`, which leaves the trunk at `from` towards `out`, `length`
/// metres long: it sags a little, then turns up to the light, or down where the species droops.
fn bough(g: &Grower, from: Vec3, (out, length): (Vec3, f32), k: u32) -> [Vec3; 4] {
    let lift = Vec3::Y * length * (0.22 - 0.4 * g.recipe.droop);
    let sway = Vec3::new(g.rand(k + 70), 0.0, g.rand(k + 80)) * 0.06 * length;
    [
        from,
        from + out * length * 0.35 - Vec3::Y * length * 0.03,
        from + out * length * 0.7 + lift * 0.4 + sway,
        from + out * length + lift,
    ]
}

/// Hangs strand number `i` from `tip`, `length` metres down and a little outwards: a thin withe of wood
/// with the foot of a leaf card on it at every step, so no card hangs in the air and the wind, which leaves
/// wood still, never pulls a card off it.
fn strand(g: &mut Grower, tip: Vec3, (i, length): (u32, f32)) {
    let size = g.recipe.leaf_size;
    let out = Vec3::new(tip.x, 0.0, tip.z).normalize_or(Vec3::X);
    let steps = (length / (size * 0.8)).ceil() as u32;
    let foot = |step: u32| tip + (out * 0.05 - Vec3::Y * size * 0.8) * step as f32;
    g.limb(&[tip, foot(steps)], WITHE, 3);
    for step in 0..steps {
        let n = i * 8 + step;
        let from = foot(step);
        g.spray(
            from,
            Vec3::NEG_Y + out * 0.15 * g.rand(n + 40),
            (n + 4000, size),
        );
    }
}

/// Dresses the tip `tip` of branch number `i` of `g`, which grew along `dir`: a tuft of leaves, a strand
/// under it on a weeping tree, or two twigs on a bare one.
fn finish(g: &mut Grower, tip: Vec3, dir: Vec3, i: u32) {
    let count = 4 + g.recipe.layers;
    if g.recipe.leaves.is_none() {
        for s in 0..2 {
            let wild = Vec3::new(g.rand(i * 4 + s + 600), 0.6, g.rand(i * 4 + s + 700));
            g.limb(
                &[tip, tip + (dir + wild).normalize() * 0.45],
                (0.012, 0.004),
                4,
            );
        }
        return;
    }
    g.tuft(tip, dir, (i * 3, count));
    if g.recipe.habit == Habit::Weeping {
        let length = g.recipe.height * (0.35 + 0.25 * g.unit(i + 90));
        strand(g, tip, (i, length));
    }
}

/// Adds the three branches of bough number `k` of `g`, whose path is `path`, with their leaves, and pushes
/// onto `spots` the tip of each, where a flower opens.
fn branches(g: &mut Grower, path: &[Vec3; 4], k: u32, spots: &mut Vec<(Vec3, Vec3)>) {
    let ahead = (path[3] - path[1]).normalize_or(Vec3::Y);
    let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    let length = path[0].distance(path[3]) * 0.5;
    let count = 4 + g.recipe.layers;
    for (b, (from, swing)) in [(path[1], 0.9), (path[2], -0.9), (path[3], 0.15)]
        .into_iter()
        .enumerate()
    {
        let i = k * 3 + b as u32;
        let dir =
            (ahead * 0.6 + side * swing + Vec3::Y * (0.35 + 0.2 * g.rand(i + 30))).normalize();
        let mid = from + dir * length * 0.5 + Vec3::Y * length * 0.05;
        let tip = from + dir * length + Vec3::Y * length * (0.12 - 0.3 * g.recipe.droop);
        g.limb(&[from, mid, tip], (BRANCH, 0.012), 5);
        g.tuft(mid, dir, (i * 3 + 1, count));
        g.tuft(from, dir + Vec3::Y, (i * 3 + 2, count / 2));
        finish(g, tip, dir, i);
        spots.push((tip, (dir + Vec3::Y).normalize()));
    }
}

/// Adds the clump of leaves bough number `k` of `g` ends in at `tip`, where the clump of its far look
/// stands and as wide: over the tip, or round it at the top of the leader, lower where the species droops.
fn mass(g: &mut Grower, tip: Vec3, k: u32) {
    let r = g.recipe;
    let radius = r.clump * (1.0 + 0.18 * g.rand(k + 30));
    let (at, radius) = match k == r.arms {
        true => (tip, radius * 1.2),
        false => (tip + Vec3::Y * radius * (0.2 - 0.5 * r.droop), radius),
    };
    clump(g, at, (k, radius));
}

/// Builds a spreading or a weeping tree: under a dense crown every bough ends in a clump of leaves round an
/// inner mass, and the densest crowns carry one more at their heart, low on the leader.
pub fn broad(g: &mut Grower) {
    let r = g.recipe;
    let top = r.height * (r.bole + 0.2);
    let path = trunk(g, top, r.girth * 0.45);
    g.heart = at(&path, 1.0) + Vec3::Y * r.height * (1.0 - r.bole) * 0.3;
    let rise = (1.25 - 0.5 * r.reach / 1.75 - 0.25 * r.droop).max(0.2);
    let mut spots = Vec::new();
    for k in 0..=r.arms {
        let share = 0.7 + 0.3 * k as f32 / r.arms.max(1) as f32;
        let turn = k as f32 * GOLDEN + 0.4 * g.rand(k + 3);
        let out = match k == r.arms {
            true => (r.axis + Grower::round(turn, 0.0) * 0.15).normalize(),
            false => Grower::round(turn, rise),
        };
        let length = match k == r.arms {
            true => r.leader,
            false => r.reach * 0.7 * (1.0 - 0.25 * share),
        } * (0.85 + 0.3 * g.unit(k + 9));
        let limb = bough(g, at(&path, share), (out, length), k);
        let foot = (girth_at(g, share, r.girth * 0.45) * 0.6).max(BRANCH + 0.01);
        g.limb(&limb, (foot, BRANCH), ROUND / 2 + 1);
        branches(g, &limb, k, &mut spots);
        mass(g, limb[3], k);
        if k == r.arms && r.mass >= DENSE {
            clump(g, limb[1], (k + 1, r.clump * 1.2));
        }
    }
    dress(g, &spots, 0.14);
}
