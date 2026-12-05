//! The vertex lattice of the cube sphere: one direction per grid vertex, the same from every face.

use std::f64::consts::FRAC_PI_4;

use bevy::math::DVec3;

use crate::world::globe::{ChunkId, Face};

/// Returns the cube coordinate of lattice line `k`, counted from the cube centre out to `half`.
fn axis(k: f64, half: f64) -> f64 {
    if k.abs() >= half {
        k.signum()
    } else {
        (k / half * FRAC_PI_4).tan()
    }
}

/// Returns the unit direction of the vertex `(gi, gj)` of `face`, counted across the whole face
/// cut into `total` cells per side.
fn on_face(face: Face, total: i64, gi: i64, gj: i64) -> DVec3 {
    let [normal, u, v] = face.axes();
    let half = total as f64;
    let a = 2.0 * gi as f64 - half;
    let b = 2.0 * gj as f64 - half;
    let cube = normal * half + u * a + v * b;
    DVec3::new(axis(cube.x, half), axis(cube.y, half), axis(cube.z, half)).normalize()
}

/// Returns the unit direction of vertex `(i, j)` of node `id` cut into `n` cells per side.
///
/// The direction only depends on where the vertex lies on the cube, so two nodes that share a
/// vertex get the same bits, also across a face edge.
pub fn dir(id: ChunkId, i: usize, j: usize, n: usize) -> DVec3 {
    dir_at(id, i as i64, j as i64, n)
}

/// Returns the unit direction of vertex `(i, j)` of node `id` cut into `n` cells per side, where `i`
/// or `j` may lie one step outside the node: within the face, the vertex of the neighbour node there,
/// and past the face edge, the vertex of the next face one step from the edge. Either way it is the
/// very vertex, bit for bit, that the node on that side draws.
pub fn dir_at(id: ChunkId, i: i64, j: i64, n: usize) -> DVec3 {
    let total = (1i64 << id.level) * n as i64;
    let gi = i64::from(id.x) * n as i64 + i;
    let gj = i64::from(id.y) * n as i64 + j;
    let inside = |g: i64| (0..=total).contains(&g);
    match inside(gi) && inside(gj) {
        true => on_face(id.face, total, gi, gj),
        false => across(id.face, total, (gi, gj)),
    }
}

/// Returns the direction of the vertex one step past the edge of `face`, cut into `total` cells per
/// side, from its edge vertex: the vertex of the next face one step in from that edge, along the same
/// lattice line of the next face. Only one of `gi` and `gj` lies past the edge.
fn across(face: Face, total: i64, (gi, gj): (i64, i64)) -> DVec3 {
    let [normal, u, v] = face.axes();
    let off = match (gi < 0, gi > total, gj < 0) {
        (true, _, _) => -u,
        (_, true, _) => u,
        (_, _, true) => -v,
        _ => v,
    };
    let edge = on_face(face, total, gi.clamp(0, total), gj.clamp(0, total));
    let next = Face::ALL
        .into_iter()
        .find(|f| f.axes()[0] == off)
        .unwrap_or(face);
    let (s, t) = next.project(edge);
    let index = |c: f64| ((c + 1.0) * 0.5 * total as f64).round() as i64;
    let inward = |k: i64| if k < total / 2 { 1 } else { total - 1 };
    let (si, ti) = (index(s), index(t));
    match next.axes()[1].dot(normal).abs() > 0.5 {
        true => on_face(next, total, inward(si), ti),
        false => on_face(next, total, si, inward(ti)),
    }
}
