//! Tests of the smooth normals: neighbours light their shared edge alike bit for bit, and a smooth hill
//! turns the light smoothly from vertex to vertex, leaning away from its top.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::math::DVec3;

use super::normals::planet_normals;
use super::tests_globe::{globe, view};
use super::*;
use crate::world::Globe;
use crate::world::globe::{ChunkId, Face};

/// Most degrees the normals of two neighbour vertices of the test hill may turn apart.
const TURN: f64 = 5.0;

/// Returns the span of node `id` cut into `n` cells: through the chunk path at the leaf level, the
/// node path above.
fn span(globe: &Arc<Globe>, id: ChunkId, n: usize) -> Span {
    let terrain = view(globe, id.face);
    match id.level == globe.leaf_level() {
        true => Span::leaf(&terrain, leaf_coord(&terrain, id), n),
        false => Span::node(&terrain, id, n),
    }
}

/// Returns the normal of every vertex of node `id` drawn at the ground height, keyed by the bits of
/// the direction of the vertex, with the bits of the normal.
fn lit(globe: &Arc<Globe>, id: ChunkId, n: usize) -> HashMap<[u64; 3], [u64; 3]> {
    let span = span(globe, id, n);
    let height = |i: i64, j: i64| span.height_at(i, j);
    let normals = planet_normals(&span, &height);
    let all = (0..=n).flat_map(|i| (0..=n).map(move |j| (i, j)));
    all.zip(normals)
        .map(|((i, j), normal)| {
            let key = span.dir(i, j).to_array().map(f64::to_bits);
            (key, normal.to_array().map(f64::to_bits))
        })
        .collect()
}

/// Returns true when `dir` is a corner of the cube, where three faces meet and each node reads a
/// different trio of neighbours.
fn cube_corner(dir: [u64; 3]) -> bool {
    let d = DVec3::from_array(dir.map(f64::from_bits)).abs();
    (d.x - d.y).abs() < 1e-9 && (d.y - d.z).abs() < 1e-9
}

/// Asserts that node `id` and its neighbour towards `step` give every vertex they share the same
/// normal, bit for bit, and returns how many vertices they share.
fn assert_lit_alike(globe: &Arc<Globe>, id: ChunkId, step: (i32, i32), n: usize) -> usize {
    let other = id.neighbor(step.0, step.1).expect("a side neighbour");
    let (ours, theirs) = (lit(globe, id, n), lit(globe, other, n));
    let shared: Vec<_> = ours
        .iter()
        .filter(|(dir, _)| theirs.contains_key(*dir) && !cube_corner(**dir))
        .collect();
    for (dir, normal) in &shared {
        assert_eq!(
            theirs[*dir], **normal,
            "{id:?} and {other:?} light a vertex apart"
        );
    }
    shared.len()
}

/// Neighbours light their shared edge alike, inside a face and across every edge of the cube, at the
/// leaf level through the chunk path and at coarse levels.
#[test]
fn neighbours_light_their_shared_edge_alike() {
    let globe = globe();
    let n = GRID_POINTS - 1;
    for face in Face::ALL {
        for level in [2, globe.leaf_level()] {
            let last = (1u32 << level) - 1;
            let inner = ChunkId {
                face,
                level,
                x: last / 2,
                y: last / 3,
            };
            assert!(assert_lit_alike(&globe, inner, (1, 0), n) >= n);
            assert!(assert_lit_alike(&globe, inner, (0, 1), n) >= n);
            for (step, x, y) in [
                ((1, 0), last, 1),
                ((-1, 0), 0, 1),
                ((0, 1), 1, last),
                ((0, -1), 1, 0),
            ] {
                let edge = ChunkId { face, level, x, y };
                assert!(assert_lit_alike(&globe, edge, step, n) >= n);
            }
        }
    }
}

/// On a smooth hill 30 m high and 100 m wide over a 512 m node of 16 m cells, the normals of two
/// neighbour vertices turn apart by no more than [`TURN`] degrees, and on its flanks every normal
/// leans away from its top.
#[test]
fn a_smooth_hill_turns_the_light_smoothly() {
    let globe = globe();
    let id = ChunkId {
        face: Face::PosZ,
        level: globe.leaf_level() - 3,
        x: 5,
        y: 6,
    };
    let n = 32;
    let span = span(&globe, id, n);
    let top = span.dir(n / 2, n / 2);
    let radius = globe.radius();
    let away = |dir: DVec3| dir.dot(top).clamp(-1.0, 1.0).acos() * radius;
    let hill = |dir: DVec3| 30.0 * (-(away(dir) / 100.0).powi(2) * 0.5).exp();
    let height = |i: i64, j: i64| hill(span.dir_at(i, j)) as f32;
    let normals = planet_normals(&span, &height);
    let at = |i: usize, j: usize| normals[i * (n + 1) + j];
    for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))) {
        for next in [at(i + 1, j), at(i, j + 1)] {
            let turn = at(i, j).dot(next).clamp(-1.0, 1.0).acos().to_degrees();
            assert!(turn < TURN, "vertex {i},{j} turns {turn} degrees");
        }
        let (dir, normal) = (span.dir(i, j), at(i, j));
        let lean = normal - dir * normal.dot(dir);
        let out = dir - top * dir.dot(top);
        if (50.0..200.0).contains(&away(dir)) {
            assert!(lean.dot(out) > 0.0, "vertex {i},{j} leans to the top");
        }
        assert!(normal.dot(dir) > 0.8);
    }
}
