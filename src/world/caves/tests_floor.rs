//! Tests of the floor a cave plan gives: it is where the rock of the built shell is, across the
//! chamber, and it lies under the ground over the cave.

use bevy::prelude::*;

use super::rig::{caves, shell, under};
use crate::world::Terrain;

/// Metres the floor of the plan may differ from the floor of the built collider.
const CLOSE: f32 = 0.6;

/// Returns the places of the chamber of a cave centred at `centre` of `radius` metres the tests read:
/// its centre and eight places at half its radius.
fn places(centre: Vec2, radius: f32) -> Vec<Vec2> {
    let ring = (0..8).map(|k| {
        let angle = k as f32 * std::f32::consts::TAU / 8.0;
        centre + Vec2::new(angle.cos(), angle.sin()) * 0.5 * radius
    });
    std::iter::once(centre).chain(ring).collect()
}

/// Across the chamber of the first caves, a ray dropped on the built collider finds the floor the plan
/// gives, within [`CLOSE`].
#[test]
fn the_floor_of_a_plan_is_the_floor_of_its_shell() {
    let terrain = Terrain::new(42);
    for plan in caves(&terrain, 4) {
        let (_, _, collider) = shell(&terrain, &plan);
        let centre = plan.chamber_center.xz();
        assert!((plan.floor_at(centre) - plan.chamber_floor_y).abs() < CLOSE);
        for at in places(centre, plan.chamber_radius) {
            let want = plan.floor_at(at);
            let got = under(&collider, Vec3::new(at.x, want + 1.0, at.y)).expect("a floor");
            assert!((got - want).abs() < CLOSE, "floor {got} for {want} at {at}");
        }
    }
}

/// The floor of every chamber lies metres under the ground over it.
#[test]
fn the_floor_of_a_chamber_lies_under_the_ground() {
    let terrain = Terrain::new(42);
    for plan in caves(&terrain, 4) {
        let view = terrain.around(plan.entry_xz.x, plan.entry_xz.y);
        let at = plan.entry_xz + plan.chamber_center.xz();
        let ground = view.height(at.x, at.y);
        let floor = plan.floor_at(plan.chamber_center.xz());
        assert!(floor < ground - 2.0, "floor {floor} under ground {ground}");
    }
}
