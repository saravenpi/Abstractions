//! Checks the twigs grown by space colonisation: a network that grows towards its points one step at a time
//! with pipe-model girths, broadleaf crowns that stay inside the crown of their far look, that cost what a
//! near tree may, and that differ from one individual to the next.

use bevy::prelude::*;

use super::colonise::{Rule, chains, colonise};
use super::rig::{near, tree, tris};
use crate::world::propmesh::grown::{Look, build};
use crate::world::solids::tests::triangles;

/// Most triangles the near look of one grown test tree has, as for the plants of home.
const MOST: usize = 4000;

/// The rule of the network check: steps of 0.2 m that feel points 1.5 m away.
const RULE: Rule = Rule {
    step: 0.2,
    sense: 1.5,
    kill: 0.3,
    lift: 0.2,
    most: 80,
    twig: 0.01,
};

/// Returns 60 points in a ball of 1 m round (0, 2, 0), spread by a fixed stir.
fn ball() -> Vec<Vec3> {
    (0..60u32)
        .map(|i| {
            let t = i as f32;
            let dir = Vec3::new((t * 2.4).cos(), (t * 0.7).sin(), (t * 2.4).sin());
            Vec3::Y * 2.0 + dir.normalize() * (0.3 + 0.7 * ((t * 0.37).fract()))
        })
        .collect()
}

/// The roots every network check grows from.
const ROOTS: [Vec3; 2] = [Vec3::ZERO, Vec3::new(0.0, 0.5, 0.0)];

/// A network grows from its roots towards its points, one step at a time, within its node budget; every
/// node comes after its parent; and a branch is as thick as the twigs it carries by the pipe model.
#[test]
fn twigs_grow_towards_free_space() {
    let (roots, nodes) = (ROOTS, colonise(&ROOTS, ball(), &RULE));
    assert!(
        nodes.len() > 10 && nodes.len() <= RULE.most,
        "{} nodes",
        nodes.len()
    );
    let reached = nodes
        .iter()
        .filter(|n| n.at.distance(Vec3::Y * 2.0) < 1.0)
        .count();
    assert!(reached > 3, "only {reached} nodes reach the ball");
    for (i, n) in nodes.iter().enumerate().skip(roots.len()) {
        let p = n.parent.expect("a grown node has a parent");
        assert!(p < i);
        assert!((n.at.distance(nodes[p].at) - RULE.step).abs() < 1e-4);
    }
    for (i, n) in nodes.iter().enumerate().filter(|(_, n)| n.kids > 0) {
        let area: f32 = nodes
            .iter()
            .filter(|k| k.parent == Some(i))
            .map(|k| k.girth * k.girth)
            .sum();
        assert!((n.girth * n.girth - area).abs() < 1e-6, "node {i}");
    }
}

/// The chains of a network draw every node but the roots exactly once.
#[test]
fn chains_draw_every_twig_once() {
    let nodes = colonise(&ROOTS, ball(), &RULE);
    let mut drawn: Vec<usize> = chains(&nodes)
        .iter()
        .flat_map(|c| c[1..].to_vec())
        .collect();
    drawn.sort_unstable();
    let grown: Vec<usize> = (ROOTS.len()..nodes.len()).collect();
    assert_eq!(drawn, grown);
}

/// Returns how far from the vertical through the foot `points` reach, and how high, in metres.
fn reach(points: impl Iterator<Item = Vec3>) -> (f32, f32) {
    points.fold((0.0, 0.0), |(wide, top), p| {
        (wide.max(p.xz().length()), top.max(p.y))
    })
}

/// Returns the near test trees the crown checks sweep.
fn trees() -> Vec<Look> {
    [
        (8.0, false, 1),
        (16.0, true, 1),
        (30.0, true, 2),
        (24.0, false, 0),
        (45.0, true, 2),
    ]
    .into_iter()
    .map(|(height, dense, age)| tree(height, dense, age))
    .collect()
}

/// The wood of a near broadleaf crown, its twigs included, reaches no farther from the trunk and no higher
/// than the far look of the tree, within a tenth or so, so the crown keeps its outline when one look takes
/// the place of the other; and the near tree costs no more than a plant of home.
#[test]
fn colonised_crowns_stay_in_the_far_crown() {
    for look in trees() {
        let far = triangles(&build(&look).into_mesh());
        let (far_wide, far_top) = reach(far.iter().flatten().copied());
        let fine = near(&look);
        let (wide, top) = reach(tris(&fine.wood).into_iter().flatten());
        assert!(
            wide <= 1.15 * far_wide,
            "{look:?}: {wide} m wide near, {far_wide} far"
        );
        assert!(
            top <= 1.1 * far_top,
            "{look:?}: {top} m tall near, {far_top} far"
        );
        assert!(fine.wood.tris() + fine.leaf.tris() <= MOST, "{look:?}");
    }
}

/// Two individuals of one species and age grow different twigs.
#[test]
fn individuals_branch_apart() {
    let first = tree(16.0, true, 1);
    let second = Look { kin: 1, ..first };
    assert_ne!(near(&first).wood.points, near(&second).wood.points);
}
