//! Tests of the inside of a cave: its walls are smooth, every tube and alcove is closed, a body stands
//! on the floor all along it, and the same seed builds the same cave.

use std::collections::HashMap;

use bevy::prelude::*;

use super::kind::{CaveKind, Mouth};
use super::layout::FLOOR;
use super::mesh::{Body, body};
use super::mouth::{Rim, rim};
use super::ore::Ores;
use super::plan::CavePlan;
use super::rig::{forced, shell, under};
use super::station::stations;
use crate::world::Terrain;
use crate::world::mesh::Frame;

/// Most degrees between the faces of two triangles of a wall that share an edge.
const BEND: f32 = 45.0;

/// Returns the tubes of the shell of `plan` on `terrain`, before the rocks of its kind are added, and
/// the rim of its mouth.
fn tubes(terrain: &Terrain, plan: &CavePlan) -> (Body, Rim) {
    let frame = Frame::at(terrain, plan.entry_xz);
    let lip = rim(terrain, plan, &frame);
    let built = body(plan, &lip, &Ores::new(terrain.globe(), &frame, plan));
    (built, lip)
}

/// Returns how many triangles of `tris` use each edge, by the indices of its ends, and the face
/// normal of the last one that did.
fn edges(body: &Body, tris: &[[u32; 3]]) -> HashMap<(u32, u32), (usize, Vec<Vec3>)> {
    let mut out: HashMap<(u32, u32), (usize, Vec<Vec3>)> = HashMap::new();
    for &[a, b, c] in tris {
        let [pa, pb, pc] = [a, b, c].map(|i| body.buf.position(i));
        let face = (pb - pa).cross(pc - pa).normalize_or_zero();
        for (p, q) in [(a, b), (b, c), (c, a)] {
            let seen = out.entry((p.min(q), p.max(q))).or_default();
            seen.0 += 1;
            seen.1.push(face);
        }
    }
    out
}

/// Every two triangles of the walls of the tubes, rings and domes, that share an edge turn less than
/// [`BEND`] degrees from each other, in every kind of cave: smooth swells, no spike, no crease.
#[test]
fn the_walls_are_smooth() {
    let terrain = Terrain::new(42);
    for kind in CaveKind::ALL {
        let plan = forced(&terrain, kind, Mouth::Cliff);
        let (body, _) = tubes(&terrain, &plan);
        let walls = &body.buf.triangles()[..body.smooth];
        let bends = edges(&body, walls).into_values().filter(|(n, _)| *n == 2);
        let worst = bends
            .map(|(_, faces)| faces[0].dot(faces[1]).clamp(-1.0, 1.0).acos().to_degrees())
            .fold(0.0, f32::max);
        assert!(worst < BEND, "{kind:?} bends {worst} degrees");
    }
}

/// Every edge of the tubes, their domes, the collars into the alcoves and the mouth is shared by two
/// triangles, but the edges of the rim, which the ground shares: every tunnel and alcove end is closed.
#[test]
fn every_tube_is_closed() {
    let terrain = Terrain::new(42);
    let mouths = [Mouth::Cliff, Mouth::Sinkhole, Mouth::Arch];
    for (kind, mouth) in CaveKind::ALL
        .into_iter()
        .flat_map(|k| mouths.map(|m| (k, m)))
    {
        let plan = forced(&terrain, kind, mouth);
        let (body, lip) = tubes(&terrain, &plan);
        let on_rim = |p: Vec3| lip.edges.iter().flatten().any(|e| e.distance(p) < 1e-4);
        for ((a, b), (count, _)) in edges(&body, body.buf.triangles()) {
            let rim = on_rim(body.buf.position(a)) && on_rim(body.buf.position(b));
            let want = if rim { 1 } else { 2 };
            assert_eq!(count, want, "edge {a} to {b} of {kind:?} {mouth:?}");
        }
    }
}

/// A body stands on the floor all along the main tube and every alcove: a ray dropped from the axis
/// lands on the flat of the trough, and from one ring to the next the floor never rises or falls
/// faster than one in one.
#[test]
fn a_body_stands_on_the_floor_along_the_spine() {
    let terrain = Terrain::new(42);
    for kind in CaveKind::ALL {
        let plan = forced(&terrain, kind, Mouth::Cliff);
        let (_, _, collider) = shell(&terrain, &plan);
        let alcoves = plan.alcoves.iter().map(|a| a.spine.as_slice());
        for spine in alcoves.chain([plan.main_spine.as_slice()]) {
            let floor: Vec<Vec3> = stations(spine)
                .iter()
                .map(|st| {
                    let want = st.node.pos.y - FLOOR * st.node.ry * st.up.y;
                    let got = under(&collider, st.node.pos).expect("a floor");
                    assert!((got - want).abs() < 0.6, "{kind:?} floor {got} for {want}");
                    st.node.pos.with_y(got)
                })
                .collect();
            for pair in floor.windows(2) {
                let run = Vec2::new(pair[1].x - pair[0].x, pair[1].z - pair[0].z).length();
                let grade = (pair[1].y - pair[0].y).abs() / run.max(1e-3);
                assert!(grade < 1.0, "{kind:?} grade {grade} at {}", pair[0]);
            }
        }
    }
}

/// The same seed builds the same cave: the same shell, triangle for triangle, and the same mineral
/// sites.
#[test]
fn the_same_seed_builds_the_same_cave() {
    let (one, two) = (Terrain::new(42), Terrain::new(42));
    let plan = forced(&one, CaveKind::Karst, Mouth::Cliff);
    let (a, _) = tubes(&one, &plan);
    let (b, _) = tubes(&two, &forced(&two, CaveKind::Karst, Mouth::Cliff));
    assert_eq!(a.buf.triangles(), b.buf.triangles());
    assert_eq!(a.sites, b.sites);
    let (_, first, _) = shell(&one, &plan);
    let (_, second, _) = shell(&two, &plan);
    assert_eq!(first, second);
}
