//! The chamfered box: six faces drawn inset from the edges, a narrow face across each of the twelve edges
//! and a small triangle at each of the eight corners. No two faces meet at a right angle, so every edge
//! catches the light, and every point stays inside the box, which is its collider.

use bevy::prelude::*;

use super::block::Block;
use super::paint::Paint;
use super::shapes::chamfer;
use super::soup::Soup;

/// The four corners of a face in outline order, as signs along the two other axes.
const ROUND: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

/// Returns the signs of a corner: `along` on the axis `axis`, `u` and `v` on the two axes after it.
fn signs(axis: usize, along: f32, u: f32, v: f32) -> Vec3 {
    let mut s = Vec3::ZERO;
    s[axis] = along;
    s[(axis + 1) % 3] = u;
    s[(axis + 2) % 3] = v;
    s
}

/// Returns where the face across `axis` of a box of half size `half` chamfered by `c` ends near the corner
/// of signs `s`, in the frame of the box.
fn inset(half: Vec3, c: f32, s: Vec3, axis: usize) -> Vec3 {
    let mut p = s * (half - Vec3::splat(c));
    p[axis] = s[axis] * half[axis];
    p
}

/// A box being drawn: its pose, its half size and its chamfer.
struct Cut {
    /// The box.
    block: Block,
    /// Half its size.
    half: Vec3,
    /// Width of its chamfer.
    c: f32,
}

impl Cut {
    /// Returns the point of the face across `axis` near the corner of signs `s`, in the frame of the base.
    fn at(&self, s: Vec3, axis: usize) -> Vec3 {
        self.block.at + self.block.rot * inset(self.half, self.c, s, axis)
    }
}

impl Soup {
    /// Adds the box `block` with every edge and corner chamfered, without recording its body.
    pub(super) fn chamfered(&mut self, block: Block, paint: Paint) {
        let cut = Cut {
            block,
            half: block.size * 0.5,
            c: chamfer(block.size),
        };
        for axis in 0..3 {
            for along in [-1.0, 1.0] {
                let face = ROUND.map(|(u, v)| cut.at(signs(axis, along, u, v), axis));
                self.facets(face, block.rot * signs(axis, along, 0.0, 0.0), paint, false);
            }
            for (u, v) in ROUND {
                self.edge(&cut, axis, (u, v), paint);
            }
        }
        for (u, v) in ROUND {
            for along in [-1.0, 1.0] {
                let s = signs(0, along, u, v);
                let p = [cut.at(s, 0), cut.at(s, 1), cut.at(s, 2)];
                self.facet(p, block.rot * s, paint, true);
            }
        }
    }

    /// Adds the chamfer of the edge of `cut` that runs along `axis` at the signs `(u, v)` of the two axes
    /// after it.
    fn edge(&mut self, cut: &Cut, axis: usize, (u, v): (f32, f32), paint: Paint) {
        let (b, d) = ((axis + 1) % 3, (axis + 2) % 3);
        let (low, high) = (signs(axis, -1.0, u, v), signs(axis, 1.0, u, v));
        let p = [
            cut.at(low, b),
            cut.at(high, b),
            cut.at(high, d),
            cut.at(low, d),
        ];
        self.facets(p, cut.block.rot * signs(axis, 0.0, u, v), paint, true);
    }
}
