//! Tests of the two refusals of a dig: a pick at its depth limit says how deep it digs and which
//! pick digs deeper, and a stone too hard for it names the pick it needs.

use bevy::math::DVec3;

use super::pick::limit::{BASE_MARGIN, guarded};
use super::pick::limit::{depth_refusal, refusal};
use super::pick::tier::{dig_depth_limit, mineral_tier};
use crate::craft::matter::Mineral;
use crate::home::{Base, FOOTPRINT};
use crate::universe::BodyId;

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
