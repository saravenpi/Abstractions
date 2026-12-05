//! Tests of what a dug region costs: a brick the pick hits is meshed again in the frame of the hit, so it
//! must stay far under a frame, and a pit must keep few bricks and small colliders.

use super::contour::contour;
use super::lit::meshed;
use super::rig::dug;
use super::rig::globe;
use crate::world::cpu::{busy, median};
use crate::world::digs::Digs;

/// The most processor time in seconds one brick may take to mesh in a test build: three times the
/// 2.5 ms the GitHub CI runner measured on v0.18.0, so a slow runner passes and a brick that grew
/// several times dearer fails.
const BUDGET: f64 = 0.0075;

/// Times the whole pit is meshed; the test reads the median.
const RUNS: usize = 5;

/// The most bricks a region may hold loaded at once.
const MOST_BRICKS: usize = 256;

/// The most triangles the collider of one brick may hold.
const MOST_TRIS: usize = 4096;

/// Every brick of a pit meshes, collider included, within [`BUDGET`] of processor time on average over
/// the median of [`RUNS`] runs, a pit keeps far fewer bricks than the budget, and no brick collider
/// passes 4k triangles.
#[test]
fn brick_meshes_in_time() {
    let globe = globe();
    let (_, live) = dug(&globe, &Digs::default());
    assert!(
        live.bricks.len() <= MOST_BRICKS,
        "{} bricks",
        live.bricks.len()
    );
    let bricks: Vec<_> = live.bricks.keys().copied().collect();
    let views: Vec<_> = bricks.iter().map(|brick| live.view(*brick)).collect();
    let mesh_all = || {
        let start = busy();
        let shapes: Vec<_> = bricks
            .iter()
            .zip(&views)
            .map(|(brick, view)| meshed(view, &live.site, *brick))
            .collect();
        assert!(shapes.iter().any(Option::is_some));
        (busy() - start) / bricks.len() as f64
    };
    let took = median((0..RUNS).map(|_| mesh_all()).collect());
    assert!(took < BUDGET, "a brick took {took} s");
    for (brick, view) in bricks.iter().zip(&views) {
        let tris = contour(view, *brick).tris.len();
        assert!(tris <= MOST_TRIS, "brick {brick} has {tris} triangles");
    }
}
