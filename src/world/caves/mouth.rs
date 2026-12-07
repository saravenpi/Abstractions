//! The mouth of a cave: the rim of the hole its portal cuts in the ground of a chunk, the ground
//! around it that its stones stand on, and the wall ring that joins that rim to the tunnel. The
//! ground mesh, the ground collider and this wall all read one rule,
//! [`CavePortal::cuts`](super::plan::CavePortal::cuts), so they meet edge for edge.

use std::collections::BTreeMap;
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::apron::apron;
use super::lip::lip;
use super::plan::{CavePlan, portal_in_chunk};
use super::ring::{RING_SIDES, Ring};
use crate::world::mesh::{Frame, GRID_POINTS, Span};
use crate::world::{CHUNK_SIZE, Terrain};

/// A grid vertex of a chunk.
type Corner = (usize, usize);

/// The rim of the hole a cave mouth cuts in the ground, in the frame of the cave.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rim {
    /// The two ends of every edge between a cut cell of the ground and one it keeps.
    pub edges: Vec<[Vec3; 2]>,
    /// The triangles of the ground every level of the chunk draws within 16 metres of the
    /// entrance, the cut cells too: the 2, 4 and 8 m grids the ground is seen on.
    pub apron: Vec<[Vec3; 3]>,
}

/// Returns the four edges of cell `(i, j)`, each with its lower corner first.
fn sides((i, j): Corner) -> [[Corner; 2]; 4] {
    let (low, high) = ((i, j), (i + 1, j + 1));
    [
        [low, (i + 1, j)],
        [low, (i, j + 1)],
        [(i + 1, j), high],
        [(i, j + 1), high],
    ]
}

/// Returns the rim of the hole the mouth of `plan` cuts in the ground of `terrain`, in `frame`, the
/// frame of the cave. It reads the chunk of the entrance in the view the chunk itself is built in,
/// with the vertices and the cut of its finest mesh and of its collider. Empty off a cave.
pub fn rim(terrain: &Terrain, plan: &CavePlan, frame: &Frame) -> Rim {
    let home = terrain.home((plan.entry_xz / CHUNK_SIZE).floor().as_ivec2(), CHUNK_SIZE);
    let Some(portal) = portal_in_chunk(&home.view, home.cell) else {
        return Rim::default();
    };
    let n = GRID_POINTS - 1;
    let span = Span::leaf(&home.view, home.cell, n);
    let origin = home.cell.as_vec2() * CHUNK_SIZE;
    let mut cut: BTreeMap<[Corner; 2], u8> = BTreeMap::new();
    let cells = (0..n).flat_map(|i| (0..n).map(move |j| (i, j)));
    for cell in cells.filter(|cell| portal.cuts(origin, span.step(), *cell)) {
        for side in sides(cell) {
            *cut.entry(side).or_default() += 1;
        }
    }
    let at = |(i, j): Corner| frame.local(span.point(i, j, span.height(i, j)));
    let kept = cut.into_iter().filter(|(_, sides)| *sides == 1);
    Rim {
        edges: kept.map(|(side, _)| side.map(at)).collect(),
        apron: apron(&home.view, home.cell, frame),
    }
}

/// Returns the turn in radians of frame position `p` around the entrance, from the right of the
/// way in `forward` toward `forward`: the angle the vertices of a ring are counted by.
pub(super) fn bearing(p: Vec3, forward: Vec2) -> f32 {
    let flat = Vec2::new(p.x, p.z);
    flat.dot(forward).atan2(flat.dot(forward.perp()))
}

/// Returns the throat of a mouth: the first ring of its lip, see [`lip`], which the wall under
/// `rim` ends on, the way in `forward`, no further than `reach` from the entrance.
pub fn throat(rim: &Rim, forward: Vec2, reach: f32) -> Ring {
    lip(rim, forward, reach, 1)
}

/// Returns the triangles that join a loop of `edges` to `ring`, a ring of vertices around it: for
/// each edge, the triangles between it and the vertices of the ring `nearest` its two ends, the index
/// of a vertex of the ring by bearing. Every edge of the loop is shared with one triangle, every edge
/// of the ring too, and the edges between the two with the next triangle: the band has no open edge
/// when the bearings of the loop turn once around the ring.
pub(super) fn stitch<T: Copy>(
    edges: &[[T; 2]],
    ring: &[T; RING_SIDES],
    nearest: impl Fn(T) -> i32,
) -> Vec<[T; 3]> {
    let sides = RING_SIDES as i32;
    let at = |k: i32| ring[k.rem_euclid(sides) as usize];
    let mut out = Vec::with_capacity(edges.len() + RING_SIDES);
    for &[a, b] in edges {
        let (from, to) = (nearest(a), nearest(b));
        let turn = (to - from + sides / 2).rem_euclid(sides) - sides / 2;
        out.push([a, b, at(to)]);
        for k in 0..turn.abs() {
            let step = turn.signum();
            out.push([a, at(from + k * step), at(from + (k + 1) * step)]);
        }
    }
    out
}

/// Returns the triangles of the wall ring of a mouth: `rim` stitched to `throat` by bearing around the
/// way in `forward`. Along the rim every wall triangle shares its edge with the ground, around the
/// throat with the tunnel, and between the two with the next wall triangle: the ring has no open edge.
pub fn wall(rim: &Rim, throat: &Ring, forward: Vec2) -> Vec<[Vec3; 3]> {
    let nearest = |p: Vec3| (bearing(p, forward) / TAU * RING_SIDES as f32).round() as i32;
    stitch(&rim.edges, throat, nearest)
}
