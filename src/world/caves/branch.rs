//! Where a side alcove leaves the main tube: a window of quads is left out of the wall of the main
//! tube, and a collar of triangles joins the edge of that window to the first ring of the alcove. The
//! collar shares every vertex of both, so the opening is closed and smooth, with no seam and no wall
//! of the main tube standing across the way into the alcove.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::buf::ShellBuf;
use super::mouth::stitch;
use super::plan::CaveAlcove;
use super::ring::RING_SIDES;
use super::station::SUB;
use super::tube::{Loop, Tube};

/// Rings of the main tube either side of the node the alcove leaves from that the window spans.
const HALF: usize = 2;

/// Sides of a ring the window reaches under the middle of the wall, down to the floor.
const BELOW: usize = 6;

/// Sides of a ring the window reaches over the middle of the wall.
const ABOVE: usize = 3;

/// The quads left out of the wall of the main tube where an alcove leaves it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    /// First ring of the left-out quads.
    first: usize,
    /// First side of the left-out quads.
    side: usize,
}

impl Window {
    /// Returns the window of `alcove` in the wall of the main tube: centred on the ring of the node it
    /// leaves from, on the wall it leaves by, reaching nearly down to the floor.
    pub fn of(alcove: &CaveAlcove) -> Self {
        let middle = if alcove.right { 0 } else { RING_SIDES / 2 };
        let low = if alcove.right { BELOW } else { ABOVE };
        Self {
            first: alcove.from * SUB - HALF,
            side: (middle + RING_SIDES - low) % RING_SIDES,
        }
    }

    /// Returns true when the quad from ring `i` and side `s` is left out.
    pub fn holds(&self, i: usize, s: usize) -> bool {
        let across = (s + RING_SIDES - self.side) % RING_SIDES;
        (self.first..self.first + 2 * HALF).contains(&i) && across < BELOW + ABOVE
    }

    /// Returns the edges around the window in the rings of `main`.
    fn edges(&self, main: &[Loop]) -> Vec<[u32; 2]> {
        let (last, span) = (self.first + 2 * HALF, BELOW + ABOVE);
        let side = |k: usize| (self.side + k) % RING_SIDES;
        let along = (self.first..last)
            .flat_map(|i| [side(0), side(span)].map(|s| [main[i][s], main[i + 1][s]]));
        let across = (0..span)
            .flat_map(|k| [self.first, last].map(|i| [main[i][side(k)], main[i][side(k + 1)]]));
        along.chain(across).collect()
    }
}

/// Joins the window `window` in the wall of `main` to the first ring of `alcove` with a collar of
/// triangles facing its axis. Each edge of the window is joined to the vertices of the ring nearest
/// it by bearing around the alcove, so the collar has no open edge.
pub fn join(buf: &mut ShellBuf, main: &Tube, alcove: &Tube, window: Window) {
    let (Some(start), Some(ring)) = (alcove.stations.first(), alcove.rings.first()) else {
        return;
    };
    let bearing = |p: Vec3| {
        let d = p - start.node.pos;
        d.dot(start.up).atan2(d.dot(start.right))
    };
    let turns = ring.map(|i| bearing(buf.position(i)));
    let nearest = |i: u32| {
        let b = bearing(buf.position(i));
        let gap = |t: f32| ((t - b + PI).rem_euclid(TAU) - PI).abs();
        let best = (0..RING_SIDES).min_by(|x, y| gap(turns[*x]).total_cmp(&gap(turns[*y])));
        best.unwrap_or(0) as i32
    };
    let edges = window.edges(&main.rings);
    let tris = stitch(&edges, ring, nearest);
    let rim = edges.iter().flatten().map(|i| buf.position(*i));
    let middle = (rim.sum::<Vec3>() / (2 * edges.len()).max(1) as f32 + start.node.pos) * 0.5;
    for tri in tris {
        let centre = tri.map(|i| buf.position(i)).into_iter().sum::<Vec3>() / 3.0;
        buf.tri(tri, middle - centre);
    }
}
