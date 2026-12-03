//! Checks that a cave keeps under the ground over its whole width: no wall of a tunnel, a room or the
//! chamber breaks out of a hillside beside it.

use bevy::prelude::*;

use super::plan::{CavePlan, build_plan, portal_in_cell};
use crate::world::Terrain;

/// Returns every cave plan within the cells -8 to 8 of `terrain`.
fn caves(terrain: &Terrain) -> Vec<CavePlan> {
    let cells = (-8..=8).flat_map(|x| (-8..=8).map(move |z| IVec2::new(x, z)));
    cells
        .filter_map(|cell| portal_in_cell(terrain, cell))
        .map(|portal| build_plan(terrain, portal))
        .collect()
}

/// Returns the lowest ground of `terrain` round ring `k` of `plan`, at its half-width, eight ways round.
fn flanks(terrain: &Terrain, plan: &CavePlan, k: usize) -> f32 {
    let node = plan.main_spine[k];
    (0..8)
        .map(|i| {
            let way = Vec2::from_angle(std::f32::consts::TAU * i as f32 / 8.0) * node.rx;
            let at = plan.entry_xz + Vec2::new(node.pos.x, node.pos.z) + way;
            terrain.height(at.x, at.y)
        })
        .fold(f32::INFINITY, f32::min)
}

/// Past the first two rings, the roof of every ring of every cave stays under the ground all round it.
#[test]
fn walls_stay_under_the_ground_beside_them() {
    for seed in [42, 7, 1] {
        let terrain = Terrain::new(seed);
        for plan in caves(&terrain) {
            for k in 2..plan.main_spine.len() {
                let node = plan.main_spine[k];
                let roof = node.pos.y + node.ry;
                let ground = flanks(&terrain, &plan, k);
                assert!(
                    roof < ground,
                    "seed {seed} cave {:?} ring {k}: roof {roof} over ground {ground}",
                    plan.id
                );
            }
        }
    }
}
