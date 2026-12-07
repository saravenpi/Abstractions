//! The ground around the mouth of a cave that its stones stand on: the triangles every level of the
//! chunk of the mouth draws near the entrance, and the lowest and highest of them under a stone, found
//! exactly, so no stone hangs over a dip between two places read on steep ground.

use bevy::prelude::*;

use super::mouth::Rim;
use crate::world::Terrain;
use crate::world::mesh::{Frame, GRID_POINTS, Span};

/// Metres from the entrance within which the ground around a mouth is kept for its stones to stand on.
const APRON: f32 = 16.0;

/// Least share a barycentric weight may fall under zero for a place still to lie in its triangle.
const EDGE: f32 = 1e-4;

/// A triangle of drawn ground, in the frame of the cave.
type Tri = [Vec3; 3];

/// Returns the triangles of the ground of chunk `cell` of `view`, in `frame`, the frame of the cave,
/// within [`APRON`] metres of the entrance, on the grid of every level the chunk is drawn at and cut
/// as its mesh is: two triangles per cell, split on the same diagonal.
pub(super) fn apron(view: &Terrain, cell: IVec2, frame: &Frame) -> Vec<Tri> {
    let mut out = Vec::new();
    for stride in [1, 2, 4] {
        let n = (GRID_POINTS - 1) / stride;
        let span = Span::leaf(view, cell, n);
        let grid: Vec<Vec3> = (0..=n)
            .flat_map(|i| (0..=n).map(move |j| (i, j)))
            .map(|(i, j)| frame.local(span.point(i, j, span.height(i, j))))
            .collect();
        let at = |i: usize, j: usize| grid[i * (n + 1) + j];
        let near = |t: &Tri| t.iter().any(|v| Vec2::new(v.x, v.z).length() < APRON);
        for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))) {
            let (a, b, c, d) = (at(i, j), at(i, j + 1), at(i + 1, j), at(i + 1, j + 1));
            out.extend([[a, b, c], [c, b, d]].into_iter().filter(near));
        }
    }
    out
}

/// Returns the height of triangle `t` over flat point `p`, or nothing when `t`, seen from above,
/// does not hold `p` or is seen edge on.
fn height(t: &Tri, p: Vec2) -> Option<f32> {
    let [a, b, c] = t.map(|v| v.xz());
    let whole = (b - a).perp_dot(c - a);
    let u = (b - p).perp_dot(c - p) / whole;
    let v = (c - p).perp_dot(a - p) / whole;
    let w = Vec3::new(u, v, 1.0 - u - v);
    (whole.abs() > 1e-6 && w.min_element() >= -EDGE)
        .then(|| w.dot(Vec3::new(t[0].y, t[1].y, t[2].y)))
}

/// Returns the heights of edge `p` to `q` where, seen from above, it crosses the circle of radius
/// `reach` around flat point `at`.
fn crossings((p, q): (Vec3, Vec3), at: Vec2, reach: f32) -> Vec<f32> {
    let (d, f) = (q.xz() - p.xz(), p.xz() - at);
    let (a, b, c) = (d.dot(d), 2.0 * f.dot(d), f.dot(f) - reach * reach);
    let disc = b * b - 4.0 * a * c;
    if a < 1e-9 || disc < 0.0 {
        return Vec::new();
    }
    let roots = [-1.0, 1.0].map(|sign| (-b + sign * disc.sqrt()) / (2.0 * a));
    let inside = roots.into_iter().filter(|s| (0.0..=1.0).contains(s));
    inside.map(|s| p.y + s * (q.y - p.y)).collect()
}

/// Returns the heights of the places of triangle `t` within `reach` of flat point `at` among which its
/// lowest and highest lie: its corners in the circle, the crossings of its edges with the circle, and
/// the lowest and highest points of the circle on its plane where the triangle holds them.
fn extremes(t: &Tri, at: Vec2, reach: f32) -> Vec<f32> {
    let corners = t
        .iter()
        .filter(|v| v.xz().distance(at) <= reach)
        .map(|v| v.y);
    let mut out: Vec<f32> = corners.collect();
    for edge in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
        out.extend(crossings(edge, at, reach));
    }
    let normal = (t[1] - t[0]).cross(t[2] - t[0]);
    let fall = Vec2::new(normal.x, normal.z) * normal.y.signum();
    let way = fall.normalize_or_zero();
    out.extend(
        [at, at + way * reach, at - way * reach]
            .iter()
            .filter_map(|p| height(t, *p)),
    );
    out
}

impl Rim {
    /// Returns true when some level of the chunk draws ground over the flat point `at` of the frame of
    /// the cave, read on its [`Rim::apron`].
    pub fn covers(&self, at: Vec2) -> bool {
        self.apron.iter().any(|t| height(t, at).is_some())
    }

    /// Returns the lowest and the highest ground any level of the chunk draws within `reach` of the
    /// flat point `at` of the frame of the cave, read on its [`Rim::apron`]; nothing when none does.
    pub fn extent(&self, at: Vec2, reach: f32) -> Option<(f32, f32)> {
        let heights = self.apron.iter().flat_map(|t| extremes(t, at, reach));
        heights.fold(None, |span, h| match span {
            None => Some((h, h)),
            Some((low, high)) => Some((f32::min(low, h), f32::max(high, h))),
        })
    }
}
