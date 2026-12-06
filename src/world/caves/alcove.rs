//! The side alcoves of a cave: short passages that leave the main tube square to it near its chamber,
//! to the right and left in turn, their floors level with the floor they leave.

use bevy::prelude::*;

use super::layout::{FLOOR, step_node, thin};
use super::plan::{CaveAlcove, CavePortal, SpineNode};
use super::shape::Shape;
use crate::universe::hash::{Rng, child};
use crate::world::Terrain;

/// Returns the first node of the alcove that leaves node `from` of the main `spine` square to its
/// right, or to its left, and the way out from the tube: it stands just past the wall, its floor level
/// with the floor of the main tube.
fn opening(spine: &[SpineNode], (from, right): (usize, bool)) -> (SpineNode, Vec2) {
    let (prev, mid, next) = (spine[from - 1].pos, spine[from], spine[from + 1].pos);
    let run = Vec2::new(next.x - prev.x, next.z - prev.z).normalize_or(Vec2::X);
    let out = if right { run.perp() } else { -run.perp() };
    let (reach, ry) = (mid.rx * 1.2 + 1.6, 2.8);
    let floor = mid.pos.y - FLOOR * mid.ry;
    let start = Vec3::new(out.x * reach, floor + FLOOR * ry + 0.05, out.y * reach);
    let first = SpineNode {
        pos: mid.pos.with_y(0.0) + start,
        rx: 3.0,
        ry,
    };
    (first, out)
}

/// Builds the side alcove that leaves node `from` of the main `spine` square to its right, or to its
/// left: its first node stands just past the wall, its floor level with the floor of the main tube, and
/// it winds on for up to three nodes as wide as it starts. The mesh opens the wall into it and rounds
/// its end. It stops before a node the ground over it is too thin for, see [`thin`], as the tunnel
/// does: an alcove run out under low ground broke through it, and the ground crossed its bore. None
/// when the ground is too thin over its first or second node.
fn build_alcove(
    view: &Terrain,
    spine: &[SpineNode],
    (from, right): (usize, bool),
    (portal, seed): (&CavePortal, u64),
) -> Option<CaveAlcove> {
    let (first, out) = opening(spine, (from, right));
    let mut rng = Rng::new(seed);
    if thin(view, portal, first) {
        return None;
    }
    let mut nodes = vec![first];
    let mut heading = out.y.atan2(out.x);
    for k in 1..=3 {
        heading += (rng.unit() as f32 - 0.5) * 0.35;
        let size = (2.8 + rng.unit() as f32 * 1.1, 2.5 + rng.unit() as f32 * 0.9);
        let step = (heading, 4.2, size.0, size.1);
        let next = step_node(view, nodes[k - 1], portal.entry_xz, step, 0.06);
        if thin(view, portal, next) {
            break;
        }
        nodes.push(next);
    }
    (nodes.len() > 1).then_some(CaveAlcove {
        spine: nodes,
        from,
        right,
    })
}

/// Returns the side alcoves of the cave of `portal` and `shape` along `spine`, as many as its dice
/// give: the first two leave from the third node from the end, right and left, the third two nodes
/// nearer the mouth. A spine too short to hold the opening of one leaves it out, and so does ground
/// too thin over its first two nodes.
pub(super) fn alcoves(
    view: &Terrain,
    portal: &CavePortal,
    shape: &Shape,
    spine: &[SpineNode],
) -> Vec<CaveAlcove> {
    let count = shape.alcoves.0 + Rng::new(child(portal.seed, 0xA1C)).below(shape.alcoves.1 + 1);
    let placed = (0..count as usize).filter_map(|a| {
        let from = spine
            .len()
            .checked_sub(3 + 2 * (a / 2))
            .filter(|f| *f >= 2)?;
        let seed = child(portal.seed, 0xA10 + a as u64);
        let joint = (from, a % 2 == 0);
        build_alcove(view, spine, joint, (portal, seed))
    });
    placed.collect()
}
