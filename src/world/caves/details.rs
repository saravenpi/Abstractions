//! The rocks a cave shell carries besides its tube: the boulders around the mouth, the stalactites
//! of the roof and the stalagmites of the floor.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::mesh::{ShellBuf, push_tri, rock_color};
use super::mouth::Rim;
use super::plan::{CavePlan, SpineNode};
use crate::universe::hash::{Rng, child};

/// Boulders tried around the mouth, one per equal turn.
const BOULDERS: usize = 12;

/// Metres a boulder stands back from the rim of the hole.
const SET_BACK: f32 = 1.3;

/// Cosine of the turn from the way in beyond which the rim is left bare: the back of the hole,
/// where the ramp starts, stays open to walk in and out.
const OPEN_BACK: f32 = -0.35;

/// Adds a faceted low-poly boulder around `center` for the portal entrance arch collar.
fn add_boulder(buf: &mut ShellBuf, center: Vec3, radii: Vec3, col: [f32; 4], seed: u64) {
    let mut rng = Rng::new(seed);
    let ring: [Vec3; 6] = std::array::from_fn(|k| {
        let a = TAU * k as f32 / 6.0;
        let j = 0.82 + rng.unit() as f32 * 0.34;
        center + Vec3::new(a.cos() * radii.x * j, 0.0, a.sin() * radii.z * j)
    });
    let (top, bot) = (center + Vec3::Y * radii.y, center - Vec3::Y * radii.y * 0.7);
    for k in 0..6 {
        let (a, b) = (ring[k], ring[(k + 1) % 6]);
        push_tri(buf, (a, b, top), (a + b + top) / 3.0 - center, col);
        push_tri(buf, (b, a, bot), (a + b + bot) / 3.0 - center, col);
    }
}

/// Adds a 6-sided tapered rocky stalactite or stalagmite from `base` to `tip`.
fn add_cone(buf: &mut ShellBuf, base: Vec3, tip: Vec3, radius: f32, col: [f32; 4]) {
    let axis = (tip - base).normalize_or(Vec3::Y);
    let right = axis.any_orthonormal_vector();
    let fwd = axis.cross(right);
    let ring: [Vec3; 6] = std::array::from_fn(|k| {
        let a = TAU * k as f32 / 6.0;
        base + (right * a.cos() + fwd * a.sin()) * radius
    });
    let mid = (base + tip) * 0.5;
    for k in 0..6 {
        let (a, b) = (ring[k], ring[(k + 1) % 6]);
        push_tri(buf, (a, b, tip), (a + b + tip) / 3.0 - mid, col);
    }
}

/// Adds the boulders of the mouth of `plan`: each stands on the ground just outside the `rim` of the
/// hole, around the brow and the sides, never at the back where the ramp starts.
fn add_boulders(buf: &mut ShellBuf, plan: &CavePlan, rim: &Rim, rng: &mut Rng) {
    let flat = |p: &Vec3| Vec2::new(p.x, p.z).normalize_or_zero();
    for k in 0..BOULDERS {
        let a = TAU * k as f32 / BOULDERS as f32;
        let way = Vec2::new(a.cos(), a.sin());
        let r = Vec3::new(
            1.2 + rng.unit() as f32 * 0.7,
            0.9 + rng.unit() as f32 * 0.6,
            1.2 + rng.unit() as f32 * 0.7,
        );
        let ends = rim.edges.iter().flatten().copied();
        let nearest = ends.max_by(|p, q| flat(p).dot(way).total_cmp(&flat(q).dot(way)));
        let Some(lip) = nearest.filter(|_| way.dot(plan.forward()) > OPEN_BACK) else {
            continue;
        };
        let pos = lip + Vec3::new(way.x * SET_BACK, 0.15, way.y * SET_BACK);
        let col = rock_color(plan.biome, pos, plan.seed, 0.2);
        add_boulder(buf, pos, r, col, child(plan.seed, 0xC01 + k as u64));
    }
}

/// Adds a stalagmite `tall` metres high on the floor beside the wall of `node`, the `i`-th of its
/// spine: left and right in turn.
fn add_stalagmite(buf: &mut ShellBuf, plan: &CavePlan, (i, node): (usize, &SpineNode), tall: f32) {
    let side = if i % 4 == 0 { 1.0 } else { -1.0 };
    let floor = Vec3::new(
        node.pos.x + side * node.rx * 0.68,
        node.pos.y - node.ry * 0.42,
        node.pos.z,
    );
    let col = rock_color(plan.biome, floor, plan.seed, -0.4);
    add_cone(buf, floor, floor + Vec3::Y * tall, 0.34, col);
}

/// Adds the boulders around the mouth plus ceiling stalactites and edge stalagmites.
pub(super) fn add_details(buf: &mut ShellBuf, plan: &CavePlan, rim: &Rim) {
    let mut rng = Rng::new(child(plan.seed, 0xB01D));
    add_boulders(buf, plan, rim, &mut rng);
    for (i, node) in plan.main_spine.iter().enumerate().skip(3) {
        let off = Vec3::new(
            (rng.unit() as f32 - 0.5) * node.rx * 0.7,
            0.0,
            (rng.unit() as f32 - 0.5) * node.rx * 0.7,
        );
        let ceil = node.pos + Vec3::Y * (node.ry * 0.92) + off;
        let len = (1.1 + rng.unit() as f32 * 1.4).min(node.ry * 0.45);
        let col = rock_color(plan.biome, ceil, plan.seed, 0.7);
        add_cone(buf, ceil, ceil - Vec3::Y * len, 0.36, col);
        if i >= 10 && i % 2 == 0 {
            add_stalagmite(buf, plan, (i, node), 0.8 + rng.unit() as f32 * 1.1);
        }
    }
}
