//! Tests of the refusals of a dig: a pick at its depth limit says how deep it digs and which pick
//! digs deeper, a stone too hard for it names the pick it needs, and the ground of the base, the rock
//! of a cave and the ground beside its mouth say that they stay whole.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::pick::limit::{BASE_MARGIN, CAVE_WORDS, MOUTH_WORDS, guarded, kept, sealed};
use super::pick::limit::{depth_refusal, refusal};
use super::pick::stance::{gated, rises};
use super::pick::tier::{Breaker, dig_depth_limit, mineral_tier};
use crate::craft::matter::Mineral;
use crate::home::{Base, FOOTPRINT};
use crate::universe::BodyId;
use crate::world::Terrain;
use crate::world::caves::plan::{build_plan, portal_in_cell};

/// A tier 1 pick at its limit names its depth and the copper pickaxe; bare hands name the stone
/// pick; the last limited tier says the next digs without end.
#[test]
fn the_depth_refusal_names_the_limit_and_the_next_pick() {
    assert_eq!(
        depth_refusal(1),
        "This pick digs to 2.5 m. A copper pickaxe digs to 4.5 m."
    );
    assert_eq!(
        depth_refusal(0),
        "Bare hands dig to 1.2 m. A basalt or flint pickaxe digs to 2.5 m."
    );
    assert_eq!(
        depth_refusal(4),
        "This pick digs to 8.5 m. A moissanite or lonsdaleite pickaxe digs as deep as you like."
    );
}

/// At the limit of a tier 1 pick the dig is refused for its depth, even in soft stone; above it,
/// siderite is refused for its hardness and copper is dug.
#[test]
fn a_dig_at_the_limit_is_refused_for_depth_and_siderite_for_hardness() {
    let limit = dig_depth_limit(1);
    let copper = mineral_tier(Mineral::Copper);
    assert_eq!(refusal(limit, 1, copper), Some(depth_refusal(1)));
    assert_eq!(
        refusal(1.0, 1, mineral_tier(Mineral::Siderite)),
        Some("Too hard! Needs a tier 2 pickaxe (copper)".to_string())
    );
    assert_eq!(refusal(1.0, 1, copper), None);
    assert_eq!(refusal(100.0, 5, mineral_tier(Mineral::Lonsdaleite)), None);
}

/// Lonsdaleite is shut to a corundum pick twice: it is too hard for it wherever it shows, in a cave
/// or a hillside, and its veins start 9 m down, under the 8.5 m that pick digs to. Moissanite still
/// breaks under the corundum pick, and the tier 5 pick it makes breaks and reaches lonsdaleite.
#[test]
fn lonsdaleite_lies_under_the_reach_of_the_corundum_pick() {
    let (start, _) = Mineral::Lonsdaleite.seam().expect("a seam");
    let need = mineral_tier(Mineral::Lonsdaleite);
    assert_eq!((start, need), (9.0, 5));
    assert_eq!(mineral_tier(Mineral::Moissanite), 4);
    let hard = "Too hard! Needs a tier 5 pickaxe (moissanite or lonsdaleite)".to_string();
    assert_eq!(refusal(1.0, 4, need), Some(hard));
    assert!(start > dig_depth_limit(4) && start < dig_depth_limit(5));
    assert_eq!(refusal(start, 4, need), Some(depth_refusal(4)));
    assert_eq!(refusal(start, 5, need), None);
}

/// A robot at the bottom of a 3 m shaft with bare hands digs the wall above its soles, whatever the
/// depth, and not the floor or the foot of the wall: a dig rises when the whole hole it carves, 0.6 m
/// around the blow of a hand, lies at or above the soles. With no robot the gate holds, and it holds
/// for every tool whichever way it digs: a stone pick at its 2.5 m limit digs no wall above it.
#[test]
fn bare_hands_dig_upward_out_of_a_shaft() {
    let ground = 6_000_000.0_f64;
    let soles = Some(ground - 3.0);
    let face = |over: f64| DVec3::Y * (ground - 3.0 + over);
    let told = |over: f64, soles: Option<f64>| {
        let deep = (3.0 - over) as f32;
        refusal(gated(deep, face(over), Breaker::Hands, soles), 0, 0)
    };
    for tool in [Breaker::Pick, Breaker::Hammer, Breaker::Other] {
        assert_eq!(gated(2.5, face(1.5), tool, soles), 2.5, "{tool:?}");
    }
    let pick = refusal(gated(2.5, face(1.5), Breaker::Pick, soles), 1, 0);
    assert_eq!(pick, Some(depth_refusal(1)));
    assert_eq!(told(1.0, soles), None);
    assert_eq!(told(0.7, soles), None);
    assert_eq!(told(0.5, soles), Some(depth_refusal(0)));
    assert_eq!(told(0.0, soles), Some(depth_refusal(0)));
    assert_eq!(told(-0.2, soles), Some(depth_refusal(0)));
    assert_eq!(told(1.0, None), Some(depth_refusal(0)));
    assert!(rises(ground, 0.85, Some(ground - 1.1)) && !rises(ground, 0.85, Some(ground - 1.0)));
    let siderite = mineral_tier(Mineral::Siderite);
    let hard = refusal(gated(2.0, face(1.0), Breaker::Hands, soles), 0, siderite);
    assert!(hard.is_some_and(|line| line.starts_with("Too hard!")));
}

/// The ground of the base and six metres around it may not be dug; the ground past it, the same place
/// on another planet and a world with no base may.
#[test]
fn the_ground_of_the_base_is_guarded() {
    let centre = DVec3::Y * 6_000_000.0;
    let base = Base {
        body: BodyId::default(),
        centre,
        up: DVec3::Y,
        east: DVec3::X,
        north: DVec3::NEG_Z,
        wake: centre,
        pad: centre,
        heading: DVec3::X,
        door: centre,
    };
    let out = |metres: f64| centre + DVec3::X * metres;
    let here = BodyId::default();
    assert!(guarded(Some(&base), here, out(0.0)));
    assert!(guarded(
        Some(&base),
        here,
        out(FOOTPRINT + BASE_MARGIN - 0.5)
    ));
    assert!(guarded(Some(&base), here, out(20.0) - DVec3::Y * 8.0));
    assert!(!guarded(
        Some(&base),
        here,
        out(FOOTPRINT + BASE_MARGIN + 0.5)
    ));
    assert!(!guarded(None, here, out(0.0)));
}

/// A dig on the floor of the chamber of a cave or on the ground of its mouth is told the rock of a
/// cave stays whole, and the air far over it is told nothing. A dig that carves a brick column away
/// from the mouth is told it is too close, a crater there is not, and 40 m out neither is.
#[test]
fn a_cave_keeps_its_rock_and_its_mouth() {
    let terrain = Terrain::new(42);
    let cells = (-8..=8).flat_map(|x| (-8..=8).map(move |z| IVec2::new(x, z)));
    let portal = cells
        .filter_map(|cell| portal_in_cell(&terrain, cell))
        .next()
        .expect("no cave in the scanned cells");
    let plan = build_plan(&terrain, portal);
    let planet = |local: Vec3| {
        let chart = plan.entry_xz + local.xz();
        terrain.embed(chart.x, local.y, chart.y)
    };
    let world = (&terrain, BodyId::default());
    let floor = plan.chamber_center.with_y(plan.chamber_floor_y);
    let entry = Vec3::Y * plan.entry_y;
    assert_eq!(kept(None, world, planet(floor)), Some(CAVE_WORDS));
    assert_eq!(kept(None, world, planet(entry)), Some(CAVE_WORDS));
    assert_eq!(kept(None, world, planet(entry + Vec3::Y * 30.0)), None);
    let beside = |metres: f32| {
        let chart = plan.entry_xz + Vec2::X * metres;
        terrain.embed(chart.x, plan.entry_y, chart.y)
    };
    assert_eq!(sealed(&terrain, beside(12.0), true), Some(MOUTH_WORDS));
    assert_eq!(sealed(&terrain, beside(12.0), false), None);
    assert_eq!(sealed(&terrain, beside(40.0), true), None);
}
