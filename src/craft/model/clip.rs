//! Outlines: turning one the right way round, drawing it in from its edge, and cutting it into
//! triangles.

use bevy::prelude::*;

/// Returns `outline` wound counter-clockwise.
pub(super) fn ccw(outline: &[Vec2]) -> Vec<Vec2> {
    let area: f32 = (0..outline.len())
        .map(|i| outline[i].perp_dot(outline[(i + 1) % outline.len()]))
        .sum();
    let mut ring = outline.to_vec();
    if area < 0.0 {
        ring.reverse();
    }
    ring
}

/// Returns the unit direction out of the counter-clockwise `ring` across its edge from corner `i`.
pub(super) fn outward(ring: &[Vec2], i: usize) -> Vec2 {
    let edge = ring[(i + 1) % ring.len()] - ring[i];
    Vec2::new(edge.y, -edge.x).normalize_or(Vec2::X)
}

/// Returns the counter-clockwise `ring` drawn `by` metres in from its edges, corner for corner.
pub(super) fn inset(ring: &[Vec2], by: f32) -> Vec<Vec2> {
    let count = ring.len();
    (0..count)
        .map(|i| {
            let (before, after) = (outward(ring, (i + count - 1) % count), outward(ring, i));
            let mitre = (before + after).normalize_or(after);
            ring[i] - mitre * by / mitre.dot(after).max(0.35)
        })
        .collect()
}

/// Returns true when `p` lies inside the triangle `a`, `b`, `c`.
fn inside(p: Vec2, [a, b, c]: [Vec2; 3]) -> bool {
    let side = |u: Vec2, v: Vec2| (v - u).perp_dot(p - u);
    side(a, b) > 0.0 && side(b, c) > 0.0 && side(c, a) > 0.0
}

/// Returns true when the corner `at` of the counter-clockwise ring left in `live` can be cut off:
/// it turns left and holds no other corner.
fn ear(ring: &[Vec2], live: &[usize], at: usize) -> bool {
    let count = live.len();
    let ids = [
        live[(at + count - 1) % count],
        live[at],
        live[(at + 1) % count],
    ];
    let [a, b, c] = ids.map(|i| ring[i]);
    (b - a).perp_dot(c - b) > 0.0
        && !live
            .iter()
            .any(|i| !ids.contains(i) && inside(ring[*i], [a, b, c]))
}

/// Returns the triangles that fill the counter-clockwise `ring`, as indices of its corners.
pub(super) fn fill(ring: &[Vec2]) -> Vec<[usize; 3]> {
    let mut live: Vec<usize> = (0..ring.len()).collect();
    let mut out = Vec::with_capacity(ring.len());
    while live.len() > 3 {
        let count = live.len();
        let at = (0..count).find(|at| ear(ring, &live, *at)).unwrap_or(0);
        out.push([
            live[(at + count - 1) % count],
            live[at],
            live[(at + 1) % count],
        ]);
        live.remove(at);
    }
    if let [a, b, c] = live[..] {
        out.push([a, b, c]);
    }
    out
}
