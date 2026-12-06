//! Tests of the ground around a mouth: its stones stand on the ground every level of its chunk draws,
//! with no gap under them and none over the hole, and the robot can walk up to it.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::entrance::{Stone, stones};
use super::kind::{CaveKind, Mouth};
use super::mouth::rim;
use super::plan::CavePlan;
use super::rig::{Tri, caves, forced, ground};
use super::tune::CUT_REACH;
use crate::space::footing::WALKABLE;
use crate::world::Terrain;
use crate::world::mesh::{Frame, Lod};

/// The worlds the tests read, by seed.
const SEEDS: [u64; 3] = [42, 7, 1234];

/// Metres a stone may stand off the ground under it before a gap shows: a few centimetres.
const GAP: f32 = 0.05;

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

/// Asserts that no part of `stone` around the mouth of `plan` hangs over the ground `tris` draws at
/// `lod`: under every point of its widest ring the ground stands no lower than [`GAP`] under the
/// ring. At the finest level, which has the hole, there is ground under every point: none lies over
/// the hole.
fn rests(plan: &CavePlan, stone: &Stone, (tris, lod): (&[Tri], Lod)) {
    let reach = stone.reach();
    let rings = (0..=6).map(|r| reach * r as f32 / 6.0);
    let spots =
        rings.flat_map(|r| (0..24).map(move |k| Vec2::from_angle(TAU * k as f32 / 24.0) * r));
    for at in spots.map(|off| stone.centre.xz() + off) {
        let ground = drawn(tris, at);
        let ground = ground
            .unwrap_or_else(|| panic!("no {lod:?} ground at {at} under a stone of {:?}", plan.id));
        let gap = stone.centre.y - ground;
        assert!(
            gap <= GAP,
            "a stone at {} floats {gap} m over the {lod:?} ground at {at} of {:?}",
            stone.centre,
            plan.id
        );
    }
}

/// Asserts that every stone around the mouth of `plan` in `terrain` rests on the ground of its chunk
/// at each level the chunk is drawn at, see [`rests`].
fn settled(terrain: &Terrain, plan: &CavePlan) {
    let frame = Frame::at(terrain, plan.entry_xz);
    let around = stones(plan, &rim(terrain, plan, &frame));
    assert!(
        !around.is_empty(),
        "no stone around the mouth of {:?}",
        plan.id
    );
    for lod in [Lod::Near, Lod::Mid, Lod::Far] {
        let tris = ground(terrain, plan, &frame, lod);
        around
            .iter()
            .for_each(|stone| rests(plan, stone, (&tris, lod)));
    }
}

/// Every stone around a mouth, of every kind of mouth, stands on the ground at the finest, middle and
/// far levels of its chunk with no gap under it, and none reaches over the hole, on every world tried.
#[test]
fn mouth_stones_rest_on_the_drawn_ground() {
    for seed in SEEDS {
        let terrain = Terrain::new(seed);
        let shapes = [Mouth::Cliff, Mouth::Sinkhole, Mouth::Arch];
        let forms = shapes.map(|mouth| forced(&terrain, CaveKind::Karst, mouth));
        let mut plans = caves(&terrain, 3);
        plans.extend(forms);
        plans.iter().for_each(|plan| settled(&terrain, plan));
    }
}

/// Returns the ground the robot walks over up to the mouth of `plan` in `terrain`, at each metre from
/// just outside the cells its hole cuts out to 6 m further, along the way in from the back of the
/// hole, where its ramp starts.
fn approach(terrain: &Terrain, plan: &CavePlan) -> Vec<Vec3> {
    let tris = ground(terrain, plan, &Frame::at(terrain, plan.entry_xz), Lod::Near);
    let (back, out) = (-plan.forward(), plan.hole() + CUT_REACH);
    let at = |k: usize| back * (out + k as f32);
    let ground =
        |p: Vec2| drawn(&tris, p).unwrap_or_else(|| panic!("no ground at {p} of {:?}", plan.id));
    (0..=6)
        .map(|k| Vec3::new(at(k).x, ground(at(k)), at(k).y))
        .collect()
}

/// The ground on the way up to the back of the hole of a mouth, where its ramp starts, never rises or
/// falls faster than the robot walks, the rise of [`WALKABLE`], on every world tried.
#[test]
fn the_way_up_to_a_mouth_is_walkable() {
    let limit = (1.0 - WALKABLE * WALKABLE).sqrt() / WALKABLE;
    for seed in SEEDS {
        let terrain = Terrain::new(seed);
        for plan in caves(&terrain, 4) {
            for pair in approach(&terrain, &plan).windows(2) {
                let grade = (pair[1].y - pair[0].y).abs() / pair[0].xz().distance(pair[1].xz());
                assert!(
                    grade < limit,
                    "grade {grade} at {} of {:?}",
                    pair[0],
                    plan.id
                );
            }
        }
    }
}
