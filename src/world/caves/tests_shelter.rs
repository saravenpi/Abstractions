//! Tests of what a cave keeps: a dig leaves the rim of its mouth alone, and a place in its chamber
//! is inside it.

use bevy::prelude::*;

use super::rig::caves;
use super::{inside, keep_rim};
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs};
use crate::world::mesh::{Frame, chunk_heights};
use crate::world::{CHUNK_SIZE, Terrain};

/// A dig over a mouth leaves the heights of its rim alone and still lowers the ground away from it.
#[test]
fn a_dig_leaves_the_rim_of_a_mouth_alone() {
    let terrain = Terrain::new(42);
    let plan = caves(&terrain, 1).remove(0);
    let coord = (plan.entry_xz / CHUNK_SIZE).floor().as_ivec2();
    let before = chunk_heights(&terrain, coord, 1);
    let mut digs = Digs::default();
    digs.push(DigStamp {
        planet: BodyId::default(),
        dir: terrain.up(plan.entry_xz.x, plan.entry_xz.y).to_array(),
        radius: 30.0,
        depth: 3.0,
    });
    let mut after = before.clone();
    assert!(digs.apply_to_grid(&terrain, coord, BodyId::default(), &mut after));
    keep_rim(&terrain, coord, &mut after);
    let origin = coord.as_vec2() * CHUNK_SIZE;
    let mut dug = 0;
    for (i, j) in (0..before.len()).flat_map(|i| (0..before.len()).map(move |j| (i, j))) {
        let at = origin + Vec2::new(i as f32, j as f32) * 2.0;
        if at.distance(plan.entry_xz) < plan.hole() + 1.5 {
            assert_eq!(after[i][j], before[i][j], "rim vertex {i} {j} moved");
        }
        dug += usize::from(after[i][j] < before[i][j]);
    }
    assert!(dug > 0, "the dig lowered nothing");
}

/// A place in the chamber of a cave is inside it; the air over its entrance and the rock far under
/// it are not.
#[test]
fn the_chamber_of_a_cave_is_inside_it() {
    let terrain = Terrain::new(42);
    let plan = caves(&terrain, 1).remove(0);
    let frame = Frame::at(&terrain, plan.entry_xz);
    let planet = |local: Vec3| frame.origin + frame.rot * local.as_dvec3();
    assert!(inside(&terrain, planet(plan.chamber_center)));
    assert!(inside(&terrain, planet(plan.main_spine[0].pos)));
    let entry = Vec3::Y * plan.entry_y;
    assert!(!inside(&terrain, planet(entry + Vec3::Y * 30.0)));
    assert!(!inside(&terrain, planet(entry - Vec3::Y * 120.0)));
}
