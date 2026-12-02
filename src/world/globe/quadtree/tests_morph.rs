//! Tests of the morph factor: its two edges, its tie to the split and merge distances, and how it
//! follows a focus that climbs.

use bevy::math::DVec3;

use super::morph::{FAR, NEAR, factor};
use super::*;

/// Returns a view from `focus` on a 6 km planet with seven levels and detail out to 370 m.
fn view(focus: DVec3) -> View {
    View {
        focus,
        radius: 6000.0,
        deepest: 7,
        reach: 370.0,
        budget: MAX_SPLITS,
        split: SPLIT,
    }
}

/// Returns a node of level 4 under the direction the tests look along, and its parent.
fn node() -> (ChunkId, ChunkId) {
    let id = leaf_at(DVec3::new(0.3, 0.8, -0.52).normalize(), 4);
    (id, parent(id).expect("a node of level 4 has a parent"))
}

/// The factor is 0 at the near edge of the range and nearer, 1 at the far edge and farther, and
/// in proportion in between.
#[test]
fn the_factor_is_0_at_the_near_edge_and_1_at_the_far_edge() {
    let range = 2356.0;
    assert_eq!(factor(0.0, range), 0.0);
    assert_eq!(factor(range * NEAR, range), 0.0);
    assert_eq!(factor(range * FAR, range), 1.0);
    assert_eq!(factor(range * 3.0, range), 1.0);
    let half = factor(range * (NEAR + FAR) / 2.0, range);
    assert!((half - 0.5).abs() < 1e-6, "{half}");
    let quarter = factor(range * (NEAR + (FAR - NEAR) / 4.0), range);
    assert!((quarter - 0.25).abs() < 1e-6, "{quarter}");
}

/// A node morphs by the distance of the focus to its parent within the range of that parent: whole
/// at the near edge, the shape of the parent at the far edge, where the parent splits.
#[test]
fn a_node_morphs_over_the_far_end_of_the_range_of_its_parent() {
    let (id, up) = node();
    let centre = up.dir(0.5, 0.5);
    let range = view(centre * 6000.0).range(up);
    let at = |share: f64| view(centre * (6000.0 + range * share)).morph(id);
    assert_eq!(at(0.0), 0.0);
    assert!(at(NEAR) < 1e-6, "{}", at(NEAR));
    assert!((at((NEAR + FAR) / 2.0) - 0.5).abs() < 1e-6);
    assert!(at(FAR) > 1.0 - 1e-6, "{}", at(FAR));
    assert_eq!(at(FAR + 0.01), 1.0);
}

/// From where its parent splits to where it merges a node has the shape of its parent whole, so
/// neither the split nor the merge moves anything, and a whole face never morphs.
#[test]
fn a_node_is_its_parent_from_the_split_to_the_merge() {
    let (id, up) = node();
    let centre = up.dir(0.5, 0.5);
    let range = view(centre * 6000.0).range(up);
    for share in [1.001, 1.1, MERGE / SPLIT, 1.3, 4.0] {
        let v = view(centre * (6000.0 + range * share));
        assert!(!v.splits_from(up, v.distance(up)));
        assert_eq!(v.morph(id), 1.0, "at {share} of the range");
    }
    let merging = view(centre * (6000.0 + range * 1.21));
    assert!(merging.merges_from(up, merging.distance(up)));
    let face = ChunkId {
        level: 0,
        x: 0,
        y: 0,
        ..id
    };
    assert_eq!(merging.morph(face), 0.0);
    assert_eq!(view(centre * 6000.0).morph(face), 0.0);
}

/// As the focus climbs straight up the factor of a node only grows, from 0 on the ground to 1, and
/// never by a step: ten metres of climb move it by a few hundredths at most.
#[test]
fn the_factor_follows_a_climb_without_a_step() {
    let (id, _) = node();
    let dir = DVec3::new(0.3, 0.8, -0.52).normalize();
    let factors: Vec<f32> = (0..3000)
        .map(|k| view(dir * (6000.0 + f64::from(k) * 10.0)).morph(id))
        .collect();
    assert_eq!(factors[0], 0.0);
    assert_eq!(factors[2999], 1.0);
    for pair in factors.windows(2) {
        assert!(pair[1] >= pair[0], "{} then {}", pair[0], pair[1]);
        assert!(pair[1] - pair[0] < 0.03, "{} then {}", pair[0], pair[1]);
    }
    assert!(factors.iter().any(|f| *f > 0.2 && *f < 0.8));
}
