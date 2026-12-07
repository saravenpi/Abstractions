//! Tests of the mouth of a cave: its wall ring is joined edge for edge to the hole cut in the ground
//! and to the tunnel, nothing under it is open and its ramp is walkable.

use bevy::prelude::*;

use super::mouth::{Rim, rim, throat, wall};
use super::plan::CavePlan;
use super::rig::{WELL_INSIDE, caves, ground, sharing, shell, under};
use crate::world::Terrain;
use crate::world::mesh::{Frame, Lod};

/// Metres over the line from the top of the ramp to the first ring a ray reading the ramp starts from.
const HEAD: f32 = 1.5;

/// Returns the height in frame metres a ray dropped into the mouth of `plan` starts from: 8 m over the
/// entrance, or 2 m over the highest end of `lip`, its rim, where a mouth in a steep slope raises its rim
/// higher. A ray must start in the open air over the hole, not inside the hill behind a high rim.
fn sky(plan: &CavePlan, lip: &Rim) -> f32 {
    let ends = lip.edges.iter().flatten();
    let top = ends.map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    (plan.entry_y + 8.0).max(top + 2.0)
}

/// Every edge of the wall ring of a mouth is shared by exactly two triangles: the ground at the rim
/// of the hole, another wall triangle, or the tunnel at the throat. The mouth has no open edge, so
/// nothing under the ground shows through it.
#[test]
fn every_edge_of_a_mouth_ring_is_shared() {
    let terrain = Terrain::new(42);
    for plan in caves(&terrain, 4) {
        let (lip, mut all, _) = shell(&terrain, &plan);
        assert!(lip.edges.len() >= 12, "rim of {} edges", lip.edges.len());
        all.extend(ground(
            &terrain,
            &plan,
            &Frame::at(&terrain, plan.entry_xz),
            Lod::Near,
        ));
        let ring = throat(&lip, plan.forward(), plan.hole());
        for [a, b, c] in wall(&lip, &ring, plan.forward()) {
            for (p, q) in [(a, b), (b, c), (c, a)] {
                let shared = sharing(&all, p, q);
                assert_eq!(shared, 2, "edge {p} to {q} of cave {:?}", plan.id);
            }
        }
    }
}

/// The rim is the edge of the hole of the finest ground mesh: each of its edges belongs to exactly
/// one ground triangle. The throat lies inside it and under it.
#[test]
fn the_rim_is_the_cut_of_the_ground() {
    let terrain = Terrain::new(42);
    for plan in caves(&terrain, 4) {
        let frame = Frame::at(&terrain, plan.entry_xz);
        let lip = rim(&terrain, &plan, &frame);
        let kept = ground(&terrain, &plan, &frame, Lod::Near);
        for [a, b] in &lip.edges {
            assert_eq!(sharing(&kept, *a, *b), 1, "rim edge {a} to {b}");
        }
        let flat = |p: &Vec3| Vec2::new(p.x, p.z).length();
        let ends = || lip.edges.iter().flatten();
        let inner = ends().map(flat).fold(f32::INFINITY, f32::min);
        let top = ends().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
        let low = ends().map(|p| p.y).fold(f32::INFINITY, f32::min);
        for vertex in throat(&lip, plan.forward(), plan.hole()) {
            let out = flat(&vertex);
            assert!(out < plan.hole() - 0.29 && out > inner - 0.89, "{vertex}");
            assert!(vertex.y < top && vertex.y > low - 0.33, "{vertex}");
        }
    }
}

/// A ray dropped from the open air anywhere well inside the rim lands on the shell: on the wall, the ramp or the floor
/// of the tunnel, never on nothing.
#[test]
fn nothing_under_a_mouth_is_open() {
    let terrain = Terrain::new(42);
    for plan in caves(&terrain, 4) {
        let (lip, _, collider) = shell(&terrain, &plan);
        let (inner, high) = (plan.hole() - WELL_INSIDE, sky(&plan, &lip));
        let steps = (-6..=6).flat_map(|x| (-6..=6).map(move |z| Vec2::new(x as f32, z as f32)));
        for at in steps
            .map(|s| s * inner / 6.0)
            .filter(|at| at.length() < inner)
        {
            let from = Vec3::new(at.x, high, at.y);
            let floor = under(&collider, from);
            let floor = floor.unwrap_or_else(|| panic!("nothing under {at} of {:?}", plan.id));
            assert!(floor > plan.entry_y - 14.0, "{floor} under {at}");
        }
    }
}

/// The way in is walkable: from the back of the hole down the ramp to the first ring of the tunnel
/// the floor never rises or falls faster than one in one, under the 50 degrees a body stands on. Over
/// the ramp the floor is read from a body's height over the line down to the first ring, not from the
/// sky: the arch of an arch mouth spans the way in over a walking body.
#[test]
fn the_ramp_of_a_mouth_is_walkable() {
    let terrain = Terrain::new(42);
    for plan in caves(&terrain, 4) {
        let (lip, _, collider) = shell(&terrain, &plan);
        let (first, way, high) = (plan.main_spine[0].pos, plan.forward(), sky(&plan, &lip));
        let back = plan.hole() - WELL_INSIDE - 1.0;
        let over = |along: f32| Vec3::new(way.x * along, high, way.y * along);
        let top = Vec3::Y * (plan.entry_y - 0.5);
        let outside = (0..=8).map(|k| over(-back * (1.0 - k as f32 / 8.0)));
        let within = (1..=12).map(|k| top.lerp(first, k as f32 / 12.0) + Vec3::Y * HEAD);
        let floor: Vec<Vec3> = outside
            .chain(within)
            .map(|from| from.with_y(under(&collider, from).expect("the ramp")))
            .collect();
        for pair in floor.windows(2) {
            let run = Vec2::new(pair[1].x - pair[0].x, pair[1].z - pair[0].z).length();
            let grade = (pair[1].y - pair[0].y).abs() / run;
            assert!(grade < 1.0, "grade {grade} at {} of {:?}", pair[0], plan.id);
        }
        let end = floor.last().expect("a floor");
        assert!(end.y < first.y - 0.5, "{end} for {first}");
    }
}
