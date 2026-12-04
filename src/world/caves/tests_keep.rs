//! Tests of what no dig opens: a blow on the rock of a cave or on the ground of its mouth is kept
//! out, open ground away from it is not, and a carve whose region would draw over a mouth is known.

use bevy::prelude::*;

use super::keep::{held, keeps, plugs};
use super::rig::{caves, shell};
use super::tune::KEEP_MOUTH;
use crate::world::Terrain;
use crate::world::mesh::Frame;

/// A dig that strikes any point of the shell of a cave is kept out: its walls, its floor, the wall
/// of its mouth and the stones around it.
#[test]
fn a_dig_on_the_rock_of_a_cave_is_kept_out() {
    let terrain = Terrain::new(42);
    for plan in caves(&terrain, 3) {
        let (_, tris, _) = shell(&terrain, &plan);
        for corner in tris.iter().flatten() {
            assert!(held(&plan, *corner), "a dig at {corner} opens the cave");
        }
        let floor = plan.chamber_center.with_y(plan.chamber_floor_y);
        assert!(held(&plan, floor) && held(&plan, plan.chamber_center));
    }
}

/// The ground behind a mouth, past the stones around it, is dug as any ground, and so are the air
/// far over a cave and the rock far under it.
#[test]
fn open_ground_away_from_a_cave_is_dug() {
    let terrain = Terrain::new(42);
    let plan = caves(&terrain, 1).remove(0);
    let back = -plan.forward() * (plan.hole() + KEEP_MOUTH + 1.0);
    assert!(!held(&plan, Vec3::new(back.x, plan.entry_y, back.y)));
    let frame = Frame::at(&terrain, plan.entry_xz);
    let planet = |local: Vec3| frame.origin + frame.rot * local.as_dvec3();
    let entry = Vec3::Y * plan.entry_y;
    assert!(keeps(&terrain, planet(entry)));
    assert!(keeps(&terrain, planet(plan.chamber_center)));
    assert!(!keeps(&terrain, planet(entry + Vec3::Y * 30.0)));
    assert!(!keeps(&terrain, planet(entry - Vec3::Y * 120.0)));
}

/// A carve on a mouth or a brick column away from it would have its region draw over the mouth; one
/// 40 m away would not.
#[test]
fn a_carve_beside_a_mouth_would_plug_it() {
    let terrain = Terrain::new(42);
    let plan = caves(&terrain, 1).remove(0);
    let at = |off: Vec2| {
        let chart = plan.entry_xz + off;
        terrain.embed(chart.x, plan.entry_y, chart.y)
    };
    assert!(plugs(&terrain, at(Vec2::ZERO)));
    assert!(plugs(&terrain, at(Vec2::new(12.0, 0.0))));
    assert!(plugs(&terrain, at(Vec2::new(0.0, -12.0))));
    assert!(!plugs(&terrain, at(Vec2::new(40.0, 0.0))));
    assert!(!plugs(&terrain, at(Vec2::new(0.0, -40.0))));
}
