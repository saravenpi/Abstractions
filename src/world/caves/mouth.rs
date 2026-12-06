//! The mouth of a cave: the rim of the hole its portal cuts in the ground of a chunk, the ground
//! around it that its stones stand on, and the wall ring that joins that rim to the tunnel. The
//! ground mesh, the ground collider and this wall all read one rule,
//! [`CavePortal::cuts`](super::plan::CavePortal::cuts), so they meet edge for edge.

use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::plan::{CavePlan, portal_in_chunk};
use super::ring::{RING_SIDES, Ring};
use crate::world::mesh::{Frame, GRID_POINTS, Span};
use crate::world::{CHUNK_SIZE, Terrain};

/// Metres the throat stays inside the rim, so the wall never folds under the ground.
const INSET: f32 = 0.8;

/// Metres the throat lies under the lowest ground of the rim beside it.
const DROP: f32 = 0.4;

/// Half width in radians of the stretch of rim a throat vertex is laid under.
const WINDOW: f32 = 0.6;

/// Metres from the entrance within which the ground around a mouth is kept for its stones to stand on.
const APRON: f32 = 16.0;

/// A grid vertex of a chunk.
type Corner = (usize, usize);

/// The rim of the hole a cave mouth cuts in the ground, in the frame of the cave.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rim {
    /// The two ends of every edge between a cut cell of the ground and one it keeps.
    pub edges: Vec<[Vec3; 2]>,
    /// The triangles of the ground every level of the chunk draws within [`APRON`] metres of the
    /// entrance, the cut cells too: the 2, 4 and 8 m grids the ground is seen on.
    pub apron: Vec<[Vec3; 3]>,
}

impl Rim {
    /// Returns the height of the lowest ground any level of the chunk draws under the flat point `at`
    /// of the frame of the cave, read on its [`Rim::apron`]; nothing off it.
    pub fn under(&self, at: Vec2) -> Option<f32> {
        let height = |[a, b, c]: &[Vec3; 3]| {
            let (pa, pb, pc) = (a.xz(), b.xz(), c.xz());
            let whole = (pb - pa).perp_dot(pc - pa);
            let u = (pb - at).perp_dot(pc - at) / whole;
            let v = (pc - at).perp_dot(pa - at) / whole;
            let w = Vec3::new(u, v, 1.0 - u - v);
            (whole.abs() > 1e-6 && w.min_element() >= -1e-4)
                .then(|| w.dot(Vec3::new(a.y, b.y, c.y)))
        };
        self.apron.iter().filter_map(height).reduce(f32::min)
    }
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

/// Returns the triangles of the ground of chunk `cell` of `view`, in `frame`, the frame of the cave,
/// within [`APRON`] metres of the entrance, on the grid of every level the chunk is drawn at and cut
/// as its mesh is: two triangles per cell, split on the same diagonal.
fn apron(view: &Terrain, cell: IVec2, frame: &Frame) -> Vec<[Vec3; 3]> {
    let mut out = Vec::new();
    for stride in [1, 2, 4] {
        let n = (GRID_POINTS - 1) / stride;
        let span = Span::leaf(view, cell, n);
        let grid: Vec<Vec3> = (0..=n)
            .flat_map(|i| (0..=n).map(move |j| (i, j)))
            .map(|(i, j)| frame.local(span.point(i, j, span.height(i, j))))
            .collect();
        let at = |i: usize, j: usize| grid[i * (n + 1) + j];
        let near = |t: &[Vec3; 3]| t.iter().any(|v| Vec2::new(v.x, v.z).length() < APRON);
        for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))) {
            let (a, b, c, d) = (at(i, j), at(i, j + 1), at(i + 1, j), at(i + 1, j + 1));
            out.extend([[a, b, c], [c, b, d]].into_iter().filter(near));
        }
    }
    out
}

/// Returns the turn in radians of frame position `p` around the entrance, from the right of the
/// way in `forward` toward `forward`: the angle the vertices of a ring are counted by.
fn bearing(p: Vec3, forward: Vec2) -> f32 {
    let flat = Vec2::new(p.x, p.z);
    flat.dot(forward).atan2(flat.dot(forward.perp()))
}

/// Returns the throat of a mouth: the ring the wall under `rim` ends on and the tunnel starts from.
/// Each vertex lies [`INSET`] metres inside the nearest rim around its bearing, no further than
/// `reach` from the entrance, and [`DROP`] metres under the lowest rim there. It turns as the rings
/// of the tunnel do: from the right of the way in `forward`, over the brow ahead, to the left and
/// the back, where the ramp starts.
pub fn throat(rim: &Rim, forward: Vec2, reach: f32) -> Ring {
    std::array::from_fn(|s| {
        let theta = TAU * s as f32 / RING_SIDES as f32;
        let beside = |p: &Vec3| ((bearing(*p, forward) - theta + PI).rem_euclid(TAU) - PI).abs();
        let lowest = |window: f32| {
            let ends = rim.edges.iter().flatten().filter(|p| beside(p) <= window);
            ends.fold((reach, f32::INFINITY), |(near, low), p| {
                (near.min(Vec2::new(p.x, p.z).length()), low.min(p.y))
            })
        };
        let (near, low) = match lowest(WINDOW) {
            (_, low) if low.is_infinite() => lowest(PI),
            found => found,
        };
        let flat = (forward.perp() * theta.cos() + forward * theta.sin()) * (near - INSET).max(1.0);
        Vec3::new(flat.x, low - DROP, flat.y)
    })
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
