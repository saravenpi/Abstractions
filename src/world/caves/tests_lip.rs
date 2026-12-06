//! Tests of the shape of a mouth: its rock is cut into small facets, no slab of it stands out of the
//! ground around the hole, on every world tried and with every kind of mouth.

use bevy::prelude::*;

use super::kind::{CaveKind, Mouth};
use super::mesh::body;
use super::mouth::rim;
use super::ore::Ores;
use super::plan::CavePlan;
use super::rig::{Tri, caves, forced, ground, shell};
use super::tune::CUT_REACH;
use crate::world::Terrain;
use crate::world::mesh::{Frame, Lod};

/// The worlds the tests read, by seed.
const SEEDS: [u64; 3] = [42, 7, 1234];

/// Metres past the hole within which a triangle belongs to the mouth.
const AROUND: f32 = 8.0;

/// Longest edge in metres of a facet of the mouth.
const EDGE: f32 = 3.0;

/// Largest facet of the mouth in square metres: little more than a cell of the finest ground.
const FACET: f32 = 2.5;

/// Metres within which a corner is an end of the rim.
const SAME: f32 = 2e-3;

/// Metres the rock past the hole may stand over the ground drawn there.
const SHOW: f32 = 0.01;

/// Returns the caves the tests read on `terrain`: its first three, and one of every mouth.
fn plans(terrain: &Terrain) -> Vec<CavePlan> {
    let mut out = caves(terrain, 3);
    out.extend(
        [Mouth::Cliff, Mouth::Sinkhole, Mouth::Arch].map(|m| forced(terrain, CaveKind::Karst, m)),
    );
    out
}

/// Returns the height of the ground `tris` draws under the flat point `at`, or nothing where none
/// lies over it. A skirt hangs straight down and holds nothing.
fn drawn(tris: &[Tri], at: Vec2) -> Option<f32> {
    let height = |[a, b, c]: &Tri| {
        let (pa, pb, pc) = (a.xz(), b.xz(), c.xz());
        let whole = (pb - pa).perp_dot(pc - pa);
        let u = (pb - at).perp_dot(pc - at) / whole;
        let v = (pc - at).perp_dot(pa - at) / whole;
        let w = Vec3::new(u, v, 1.0 - u - v);
        (whole.abs() > 1e-4 && w.min_element() >= -1e-4).then(|| w.dot(Vec3::new(a.y, b.y, c.y)))
    };
    tris.iter().filter_map(height).reduce(f32::max)
}

/// Every facet of the shell within [`AROUND`] metres of the hole of a mouth, its stones, its arch,
/// the band down to the tunnel and the first rings of the tunnel, has no edge longer than [`EDGE`]
/// and covers no more than [`FACET`]. The wall from the rim down to the throat is left out: its top
/// edges are the edges of the 2 m ground it is joined to.
#[test]
fn a_mouth_has_no_slab() {
    for seed in SEEDS {
        let terrain = Terrain::new(seed);
        for plan in plans(&terrain) {
            let (lip, tris, _) = shell(&terrain, &plan);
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

/// No rock of the tunnel or of the band of a mouth, its stones aside, stands over the finest ground
/// drawn past the cells its hole cuts: nothing of the shell juts out of the grass around a mouth.
#[test]
fn no_mouth_rock_stands_out_of_the_ground() {
    for seed in SEEDS {
        let terrain = Terrain::new(seed);
        for plan in plans(&terrain) {
            let frame = Frame::at(&terrain, plan.entry_xz);
            let lip = rim(&terrain, &plan, &frame);
            let made = body(&plan, &lip, &Ores::new(&terrain, &frame)).buf;
            let tris = ground(&terrain, &plan, &frame, Lod::Near);
            let corners = made.triangles().iter().flatten().map(|k| made.position(*k));
            let past = |p: &Vec3| {
                (plan.hole() + CUT_REACH..plan.hole() + AROUND).contains(&p.xz().length())
            };
            for p in corners.filter(past) {
                let over = drawn(&tris, p.xz()).map(|g| p.y - g);
                assert!(
                    over.is_none_or(|o| o <= SHOW),
                    "rock at {p} stands {over:?} m out of {:?}",
                    plan.id
                );
            }
        }
    }
}
