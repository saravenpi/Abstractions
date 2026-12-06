//! Tests of the shape of a mouth: its rock is cut into small facets, no slab of it stands out of the
//! ground around the hole, its lip turns down smoothly, and the ground around it turns to rock with
//! no edge, on every world tried and with every kind of mouth.

use bevy::prelude::*;

use super::kind::{CaveKind, Mouth};
use super::lip::rockiness;
use super::look::smooth_normals;
use super::mesh::body;
use super::mouth::rim;
use super::ore::Ores;
use super::plan::{CavePlan, CavePortal, build_plan};
use super::rig::{Tri, caves, forced, ground, portals, shell};
use super::tune::{CUT_REACH, LIP_BLEND, LIP_FILLET};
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

/// Most degrees the smooth normals at the corners of one facet of a lip may differ by.
const BEND: f32 = 45.0;

/// Metres between two places the share of rock is read at going out from a mouth.
const PACE: f32 = 0.05;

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

/// Returns the most radians the smooth `normals` at the three corners of facet `k` differ by.
fn bend(normals: &[[f32; 3]], k: usize) -> f32 {
    let [a, b, c] = [0, 1, 2].map(|n| Vec3::from(normals[3 * k + n]));
    [a.angle_between(b), b.angle_between(c), c.angle_between(a)]
        .into_iter()
        .fold(0.0, f32::max)
}

/// Returns the share of rock of the ground around the mouth of `portal`, read every [`PACE`] metres
/// going out from a metre inside its hole to 9 metres past it.
fn outward(portal: &CavePortal) -> Vec<f32> {
    let start = portal.hole() - 1.0;
    (0..=200)
        .map(|k| portal.entry_xz + Vec2::new(start + k as f32 * PACE, 0.0))
        .map(|at| rockiness(portal, at))
        .collect()
}

/// The lip of every mouth turns down smoothly: the smooth normals the cave look gives the corners of
/// each facet of its rounded lip, inside the hole and no deeper than the fillet under the lowest rim,
/// differ by less than [`BEND`] degrees. The wall from the rim is left out, as above.
#[test]
fn the_lip_turns_down_smoothly() {
    for seed in SEEDS {
        let terrain = Terrain::new(seed);
        for plan in plans(&terrain) {
            let (lip, tris, _) = shell(&terrain, &plan);
            let ends: Vec<Vec3> = lip.edges.iter().flatten().copied().collect();
            let floor = ends.iter().map(|p| p.y).fold(f32::INFINITY, f32::min) - LIP_FILLET - 0.3;
            let corners: Vec<Vec3> = tris.iter().flatten().copied().collect();
            let normals = smooth_normals(&corners);
            let on_rim = |p: &Vec3| ends.iter().any(|e| e.distance(*p) < SAME);
            let lipped = |t: &Tri| {
                t.iter()
                    .all(|p| p.xz().length() < plan.hole() && p.y > floor)
            };
            for (k, t) in tris
                .iter()
                .enumerate()
                .filter(|(_, t)| lipped(t) && !t.iter().any(&on_rim))
            {
                let most = bend(&normals, k);
                assert!(
                    most.to_degrees() < BEND,
                    "lip facet {t:?} bends {} degrees of {:?}",
                    most.to_degrees(),
                    plan.id
                );
            }
        }
    }
}

/// The ground around a mouth turns from rock to its own ground with no jump: going out from the
/// entrance, the share of rock is whole up to past the rim, falls without ever rising, by no more
/// than the steepest a smoothstep over [`LIP_BLEND`] falls, and is gone past it. Every end of the rim
/// is bare rock, the same as the wall it is joined to.
#[test]
fn the_ground_turns_to_rock_with_no_jump() {
    for seed in SEEDS {
        let terrain = Terrain::new(seed);
        for portal in portals(&terrain, 3) {
            let shares = outward(&portal);
            assert_eq!(
                (shares[0], shares[shares.len() - 1]),
                (1.0, 0.0),
                "{:?}",
                portal.id
            );
            for pair in shares.windows(2) {
                let fall = pair[0] - pair[1];
                assert!(
                    (0.0..=1.5 * PACE / LIP_BLEND + 1e-4).contains(&fall),
                    "a jump of {fall} at {:?}",
                    portal.id
                );
            }
            let plan = build_plan(&terrain, portal);
            let lip = rim(&terrain, &plan, &Frame::at(&terrain, plan.entry_xz));
            for end in lip.edges.iter().flatten() {
                assert_eq!(
                    rockiness(&portal, plan.entry_xz + end.xz()),
                    1.0,
                    "rim end {end}"
                );
            }
        }
    }
}
