//! Tests of the size of the facets of a mouth: its rock is cut into small facets, with no slab, on
//! every world tried and with every kind of mouth.

use bevy::prelude::*;

use super::details::add_details;
use super::mesh::body;
use super::mouth::{Rim, rim};
use super::ore::Ores;
use super::plan::CavePlan;
use super::rig::Tri;
use super::tests_lip::{AROUND, SAME, SEEDS, plans};
use crate::world::Terrain;
use crate::world::mesh::Frame;

/// Longest edge in metres of a facet of the mouth.
const EDGE: f32 = 3.0;

/// Largest facet of the mouth in square metres: little more than a cell of the finest ground.
const FACET: f32 = 2.5;

/// Returns the triangles the mouth of `plan` adds to its shell, with the rim of its hole: its lip,
/// the band down to the tunnel, its stones and its arch. The walls of the tubes are left out: their
/// facets are as large as the rings of the tunnel, a chamber's the largest, near the mouth or not.
fn mouth_tris(terrain: &Terrain, plan: &CavePlan) -> (Rim, Vec<Tri>) {
    let frame = Frame::at(terrain, plan.entry_xz);
    let lip = rim(terrain, plan, &frame);
    let made = body(plan, &lip, &Ores::new(terrain, &frame));
    let mut buf = made.buf;
    add_details(&mut buf, plan, &lip);
    let tris = buf.triangles()[made.smooth..]
        .iter()
        .map(|t| t.map(|k| buf.position(k)))
        .collect();
    (lip, tris)
}

/// Every facet the mouth adds within [`AROUND`] metres of its hole, see [`mouth_tris`], has no edge
/// longer than [`EDGE`] and covers no more than [`FACET`]. The wall from the rim down to the throat is
/// left out: its top edges are the edges of the 2 m ground it is joined to.
#[test]
fn a_mouth_has_no_slab() {
    for seed in SEEDS {
        let terrain = Terrain::new(seed);
        for plan in plans(&terrain) {
            let (lip, tris) = mouth_tris(&terrain, &plan);
            let ends: Vec<Vec3> = lip.edges.iter().flatten().copied().collect();
            let on_rim = |p: &Vec3| ends.iter().any(|e| e.distance(*p) < SAME);
            let near = |t: &&Tri| t.iter().all(|p| p.xz().length() < plan.hole() + AROUND);
            for t in tris.iter().filter(near).filter(|t| !t.iter().any(&on_rim)) {
                let [a, b, c] = *t;
                let edge = [a.distance(b), b.distance(c), c.distance(a)]
                    .into_iter()
                    .fold(0.0, f32::max);
                let area = (b - a).cross(c - a).length() * 0.5;
                assert!(
                    edge <= EDGE && area <= FACET,
                    "facet {t:?}: {edge} m, {area} m2 of {:?}",
                    plan.id
                );
            }
        }
    }
}
