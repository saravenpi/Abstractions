//! Tests of the hide: every body that grows one, near and far, gets a closed skin within its budget,
//! with finite points, unit normals and weights on at most four of its own parts summing to 1, and
//! the skin stays within the reach of the plain shapes and the masses of its parts, and a hide split
//! by finish keeps every triangle once.

use std::collections::HashMap;

use bevy::math::Vec3;

use super::tune::ROOT_BLEND;
use super::{Grain, Hide, shape, split};
use crate::life::body::shape::geometry;
use crate::life::body::tests::every;
use crate::life::body::{Body, frames};

/// Most triangles of a near hide: the rigid pieces share the 25 000 of an animal with it.
const NEAR_BUDGET: usize = 20_000;

/// Most triangles of a far hide.
const FAR_BUDGET: usize = 2_500;

/// One body in this many grows its hides, to keep the test short.
const EVERY: usize = 32;

/// Largest share of the edges of a hide that are not shared by exactly two triangles.
const OPEN_SHARE: usize = 50;

/// Calls `check` on the near and the far hide of one body in [`EVERY`] that grows one, and returns
/// how many hides it checked.
fn hides(mut check: impl FnMut(&Body, &Hide, Grain)) -> usize {
    let (mut seen, mut grown) = (0, 0);
    every(|body, _, _| {
        seen += 1;
        if seen % EVERY != 0 {
            return;
        }
        for grain in [Grain::Near, Grain::Far] {
            if let Some(hide) = shape(body, grain, 0) {
                check(body, &hide, grain);
                grown += 1;
            }
        }
    });
    grown
}

/// Returns the number of edges of `hide` and how many of them are not shared by two triangles.
fn open(hide: &Hide) -> (usize, usize) {
    let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
    for t in hide.corners.as_chunks::<3>().0 {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            *edges.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    let odd = edges.values().filter(|n| **n != 2).count();
    (edges.len(), odd)
}

#[test]
fn every_hide_is_closed_and_within_its_budget() {
    let grown = hides(|body, hide, grain| {
        let triangles = hide.corners.len() / 3;
        let budget = match grain {
            Grain::Near => NEAR_BUDGET,
            Grain::Far => FAR_BUDGET,
        };
        assert!(
            triangles <= budget,
            "{grain:?} {triangles} triangles, {} m",
            body.length
        );
        assert_eq!(hide.corners.len() % 3, 0);
        assert!(
            hide.corners
                .iter()
                .all(|&c| (c as usize) < hide.points.len())
        );
        let (edges, odd) = open(hide);
        assert!(
            odd * OPEN_SHARE <= edges,
            "{grain:?} {odd} of {edges} edges open"
        );
    });
    assert!(grown > 20, "only {grown} hides grown");
}

#[test]
fn every_point_is_finite_with_a_unit_normal_and_whole_weights() {
    hides(|body, hide, _| {
        let count = hide.points.len();
        assert_eq!(hide.normals.len(), count);
        assert_eq!(hide.joints.len(), count);
        assert_eq!(hide.weights.len(), count);
        for i in 0..count {
            assert!(hide.points[i].is_finite());
            assert!((hide.normals[i].length() - 1.0).abs() < 1e-3);
            let sum: f32 = hide.weights[i].iter().sum();
            assert!((sum - 1.0).abs() < 1e-4, "weights sum to {sum}");
            for (joint, weight) in hide.joints[i].iter().zip(hide.weights[i]) {
                assert!(usize::from(*joint) < body.parts.len());
                let drawn = hide.parts >> *joint & 1 == 1;
                assert!(
                    weight == 0.0 || drawn,
                    "weight on part {joint}, not in the hide"
                );
            }
        }
    });
}

/// Returns the boxes a point of `hide` on `body` may lie in, each in the frame of its part with the
/// slack of its blend: the plain shape of every part of the hide, and every mass on one.
fn boxes(body: &Body, hide: &Hide) -> Vec<(usize, Vec3, Vec3, f32)> {
    let cell = 2.5 * hide.cell;
    let plain = (0..body.parts.len())
        .filter(|&i| hide.parts >> i & 1 == 1)
        .map(|i| {
            let soup = geometry(&body.parts[i]);
            let corners = soup.faces.iter().flat_map(|f| f.corners);
            let (low, high) =
                corners.fold((Vec3::MAX, Vec3::MIN), |(l, h), c| (l.min(c), h.max(c)));
            let slack = ROOT_BLEND * 0.5 * body.parts[i].size.max_element() + cell;
            (i, low, high, slack)
        });
    let masses = body.masses.iter().filter(|m| hide.parts >> m.part & 1 == 1);
    let masses = masses.map(|m| {
        let slack = ROOT_BLEND * m.radii.max_element() + cell;
        (usize::from(m.part), m.at - m.radii, m.at + m.radii, slack)
    });
    plain.chain(masses).collect()
}

#[test]
fn a_hide_stays_within_the_reach_of_its_plain_parts_and_masses() {
    hides(|body, hide, grain| {
        let rest = frames(&body.parts);
        let boxes = boxes(body, hide);
        for p in &hide.points {
            let inside = boxes.iter().any(|&(i, low, high, slack)| {
                let local = rest[i].1.inverse() * (*p - rest[i].0);
                local.cmpge(low - Vec3::splat(slack)).all()
                    && local.cmple(high + Vec3::splat(slack)).all()
            });
            assert!(
                inside,
                "{grain:?} point {p} out of reach, {} m body",
                body.length
            );
        }
    });
}

#[test]
fn a_split_hide_keeps_every_triangle_once_in_one_piece_per_finish() {
    hides(|_, hide, _| {
        let mut painted = hide.clone();
        painted.finishes = (0..hide.points.len()).map(|i| (i % 3) as u8).collect();
        let pieces = split(&painted);
        let triangles: usize = pieces.iter().map(|(_, p)| p.corners.len() / 3).sum();
        assert_eq!(triangles, hide.corners.len() / 3);
        for (finish, piece) in &pieces {
            assert!(
                piece
                    .corners
                    .iter()
                    .all(|&c| (c as usize) < piece.points.len())
            );
            assert_eq!(piece.joints.len(), piece.points.len());
            assert_eq!(piece.finishes.len(), piece.points.len());
            assert!(piece.finishes.contains(finish));
        }
        assert!(pieces.windows(2).all(|w| w[0].0 < w[1].0));
    });
}

#[test]
fn the_same_body_grows_the_same_hide() {
    let mut first: Vec<Hide> = Vec::new();
    hides(|_, hide, _| first.push(hide.clone()));
    let mut again = first.iter();
    hides(|_, hide, _| assert_eq!(Some(hide), again.next()));
}
