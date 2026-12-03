//! The rocks a cave shell carries besides its tube, by kind: stalactites and stalagmites in karst and
//! grottos, columns where they meet in a karst chamber, thin icicles in ice, small drips in lava tubes
//! and crevices, and the rock around the mouth, see [`super::entrance`].

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::buf::ShellBuf;
use super::entrance::add_entrance;
use super::kind::CaveKind;
use super::layout::FLOOR;
use super::mesh::rock_color;
use super::mouth::Rim;
use super::plan::{CavePlan, SpineNode};
use crate::universe::hash::{Rng, child};

/// Half-width in metres from which a node of a karst cave is chamber enough for columns.
const HALL: f32 = 4.5;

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
        buf.push_tri((a, b, tip), (a + b + tip) / 3.0 - mid, col);
    }
}

/// Returns the floor point `reach` of the half-width across from node `i` of `spine`, to its left and
/// right in turn, clear of the way along the middle of the floor.
fn beside(spine: &[SpineNode], i: usize, reach: f32) -> Vec3 {
    let node = spine[i];
    let (back, ahead) = (spine[i - 1].pos, spine[(i + 1).min(spine.len() - 1)].pos);
    let across = Vec2::new(ahead.x - back.x, ahead.z - back.z)
        .normalize_or(Vec2::X)
        .perp();
    let side = (if i.is_multiple_of(4) { 1.0 } else { -1.0 }) * node.rx * reach;
    let floor = node.pos.y - node.ry * FLOOR;
    Vec3::new(
        node.pos.x + across.x * side,
        floor,
        node.pos.z + across.y * side,
    )
}

/// Adds a column where a stalactite has met a stalagmite, beside the middle of a wide `node`: two
/// cones from the floor and from the roof that touch at a waist.
fn add_column(buf: &mut ShellBuf, plan: &CavePlan, (i, node): (usize, &SpineNode)) {
    let floor = beside(&plan.main_spine, i, 0.55);
    let roof = floor.with_y(node.pos.y + node.ry * 0.86);
    let waist = floor.lerp(roof, 0.55);
    let col = rock_color(plan.kind, floor, plan.seed, 0.0);
    add_cone(buf, floor, waist, 0.75, col);
    add_cone(buf, roof, waist - Vec3::Y * 0.2, 0.6, col);
}

/// Returns how long the drips of a roof of `kind` are, how thick, and how many per node.
fn drips(kind: CaveKind) -> (f32, f32, usize) {
    match kind {
        CaveKind::Ice => (2.2, 0.16, 2),
        CaveKind::LavaTube | CaveKind::Crevice => (0.5, 0.14, 1),
        CaveKind::Sea => (0.0, 0.0, 0),
        CaveKind::Karst | CaveKind::Grotto => (1.4, 0.36, 1),
    }
}

/// Adds the drips of the roof of `node`: stalactites, icicles or lava drips by the kind of `plan`.
fn add_roof(buf: &mut ShellBuf, plan: &CavePlan, node: &SpineNode, rng: &mut Rng) {
    let (long, thick, count) = drips(plan.kind);
    for _ in 0..count {
        let off = Vec3::new(rng.unit() as f32 - 0.5, 0.0, rng.unit() as f32 - 0.5) * node.rx * 0.7;
        let ceil = node.pos + Vec3::Y * (node.ry * 0.92) + off;
        let len = (long * (0.8 + rng.unit() as f32)).min(node.ry * 0.45);
        let col = rock_color(plan.kind, ceil, plan.seed, 0.7);
        add_cone(buf, ceil, ceil - Vec3::Y * len, thick, col);
    }
}

/// Adds the rock around the mouth, then the drips of every roof past the mouth, the stalagmites of
/// karst, grottos and ice in their rooms and deep in, and the columns of karst rooms and chambers.
pub(super) fn add_details(buf: &mut ShellBuf, plan: &CavePlan, rim: &Rim) {
    add_entrance(buf, plan, rim);
    let mut rng = Rng::new(child(plan.seed, 0xD21));
    let floored = matches!(
        plan.kind,
        CaveKind::Karst | CaveKind::Grotto | CaveKind::Ice
    );
    for (i, node) in plan.main_spine.iter().enumerate().skip(3) {
        add_roof(buf, plan, node, &mut rng);
        if plan.kind == CaveKind::Karst && node.rx >= HALL && i % 2 == 1 {
            add_column(buf, plan, (i, node));
        } else if floored && (i >= 10 || node.rx >= HALL * 0.8) && i % 2 == 0 {
            let floor = beside(&plan.main_spine, i, 0.68);
            let col = rock_color(plan.kind, floor, plan.seed, -0.4);
            add_cone(
                buf,
                floor,
                floor + Vec3::Y * (0.8 + rng.unit() as f32 * 1.1),
                0.34,
                col,
            );
        }
    }
}
