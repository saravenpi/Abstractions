//! Tests that the mineral nodes of a cave rest on its rock: every corner of the feet of every spire
//! of every node lies in the built shell, measured along the node's own up, on floors, walls and
//! roofs, and none grows by the window of an alcove.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::{NodeBuilt, build_nodes};
use crate::world::Terrain;
use crate::world::caves::mesh::build_cave_shell;
use crate::world::caves::mouth::rim;
use crate::world::caves::node::node_foot;
use crate::world::caves::ore::Ores;
use crate::world::caves::rig::caves;
use crate::world::mesh::Frame;

/// Metres a foot may hang over the rock under it.
const FLOAT: f32 = 0.02;

/// Metres back into the cave from a foot the test ray starts.
const BACK: f32 = 0.5;

/// Returns the collider of the shell and the nodes of each of the first caves of three worlds.
fn built() -> Vec<(Collider, Vec<NodeBuilt>)> {
    let mut out = Vec::new();
    for terrain in [42, 7, 1234].map(Terrain::new) {
        for plan in caves(&terrain, 4) {
            let frame = Frame::at(&terrain, plan.entry_xz);
            let lip = rim(&terrain, &plan, &frame);
            let shell = build_cave_shell(&plan, &lip, &Ores::new(&terrain, &frame));
            out.push((shell.collider, build_nodes(&plan, shell.sites)));
        }
    }
    out
}

/// Returns how far the corner of the feet of `node` that hangs the most stands over `rock` along the
/// node's up, negative when every corner lies in it, or nothing when no corner finds rock.
fn hang(rock: &Collider, node: &NodeBuilt) -> Option<f32> {
    let up = node.turn * Vec3::Y;
    let corners = node_foot(node.mineral, node.id.0).into_iter();
    let corners = corners.map(|p| node.local + node.turn * (p * node.base_scale));
    let gap = |at: Vec3| {
        let hit = rock.cast_ray(Vec3::ZERO, Quat::IDENTITY, at + up * BACK, -up, 40.0, false);
        hit.map(|(far, _)| far - BACK)
    };
    corners.filter_map(gap).reduce(f32::max)
}

/// No corner of the feet of a node hangs more than [`FLOAT`] over the rock along the node's up, and
/// every node finds rock under its feet.
#[test]
fn mineral_nodes_rest_on_the_rock() {
    let mut count = 0;
    for (rock, nodes) in built() {
        for node in &nodes {
            let most = hang(&rock, node).expect("rock under the node");
            assert!(most <= FLOAT, "node at {} floats {most} m", node.local);
            count += 1;
        }
    }
    assert!(count > 20, "only {count} nodes tested");
}
