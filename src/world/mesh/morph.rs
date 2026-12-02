//! Geomorphing: the shape a coarse node takes on the grid of its parent, so that the four children
//! of a node can turn into it, and it into them, with nothing moving on the screen.
//!
//! A node is drawn with more cells than the quarter of its parent that covers it. Every vertex of the
//! node has a place on the triangles of that quarter, every triangle of the node lies whole inside one
//! of them, and that one has a normal and a colour. The mesh stores the three as its one morph target:
//! at factor 0 the node is drawn as it is, at factor 1 exactly as its parent draws that ground.

use bevy::prelude::*;

use super::frame::Frame;
use super::patch::Patch;
use crate::world::shapes::FlatMesh;

/// A triangle of a grid: its cell `(i, j)` and which of the two triangles of the cell it is.
pub type Tri = (usize, usize, usize);

/// What a node drew: its ground as its mesh shows it, kept so that its children can morph to it
/// without reading the planet again.
pub struct Relief {
    /// The frame the vertices are stored in.
    pub(super) frame: Frame,
    /// Cells along one side of the node.
    pub(super) cells: usize,
    /// The vertices, vertex `(i, j)` at index `i * (cells + 1) + j`.
    pub(super) points: Vec<Vec3>,
    /// The colours of the two triangles of every cell, cell `(i, j)` at `i * cells + j`.
    pub(super) colours: Vec<[[f32; 4]; 2]>,
}

impl Relief {
    /// Returns the relief of a node drawn from `patch` in `frame` with the cell colours `colours`.
    pub(super) fn of(frame: &Frame, patch: &Patch, colours: Vec<[[f32; 4]; 2]>) -> Self {
        Self {
            frame: *frame,
            cells: patch.cells(),
            points: patch.positions().to_vec(),
            colours,
        }
    }
}

/// The quarter of its parent that covers a node, as the parent draws it, in the frame of the node.
pub struct Morph {
    /// Cells of the node along one cell of the parent.
    pub(super) ratio: usize,
    /// Cells of the parent along one side of the node.
    pub(super) cells: usize,
    /// The vertices of the parent over the node, vertex `(a, b)` at index `a * (cells + 1) + b`.
    pub(super) points: Vec<Vec3>,
    /// The colours of the two triangles of every cell of the parent, cell `(a, b)` at `a * cells + b`.
    pub(super) colours: Vec<[[f32; 4]; 2]>,
}

impl Morph {
    /// Returns the triangle of the parent that holds triangle `half` of cell `(i, j)` of the node:
    /// the one its centroid lies in, which is never on a diagonal of the parent.
    pub fn over(&self, (i, j, half): Tri) -> Tri {
        let wide = 3 * self.ratio;
        let (x, y) = (3 * i + 1 + half, 3 * j + 1 + half);
        (x / wide, y / wide, usize::from(x % wide + y % wide > wide))
    }

    /// Returns a triangle of the parent that holds vertex `(i, j)` of the node.
    fn under(&self, i: usize, j: usize) -> Tri {
        let last = self.cells.saturating_sub(1);
        let (a, b) = ((i / self.ratio).min(last), (j / self.ratio).min(last));
        let past = (i - a * self.ratio) + (j - b * self.ratio) > self.ratio;
        (a, b, usize::from(past))
    }

    /// Returns where the parent draws vertex `(i, j)` of the node, which lies on its triangle `tri`.
    pub fn at(&self, (a, b, half): Tri, [i, j]: [usize; 2]) -> Vec3 {
        let corner = |da: usize, db: usize| self.points[(a + da) * (self.cells + 1) + b + db];
        let u = i as f32 / self.ratio as f32 - a as f32;
        let v = j as f32 / self.ratio as f32 - b as f32;
        let (low, high) = (corner(0, 0), corner(1, 1));
        match half {
            0 => low + (corner(1, 0) - low) * u + (corner(0, 1) - low) * v,
            _ => high + (corner(0, 1) - high) * (1.0 - u) + (corner(1, 0) - high) * (1.0 - v),
        }
    }

    /// Returns the unit normal of triangle `tri` of the parent, wound as the parent winds it.
    pub fn normal(&self, (a, b, half): Tri) -> Vec3 {
        let corners = match half {
            0 => [(0, 0), (0, 1), (1, 0)],
            _ => [(1, 0), (0, 1), (1, 1)],
        };
        let [p, q, r] = corners.map(|(da, db)| self.points[(a + da) * (self.cells + 1) + b + db]);
        (q - p).cross(r - p).normalize_or_zero()
    }

    /// Returns the colour the parent gives its triangle `tri`.
    pub fn colour(&self, (a, b, half): Tri) -> [f32; 4] {
        self.colours[a * self.cells + b][half]
    }

    /// Returns where the parent draws vertex `(i, j)` of the node, for a vertex taken alone: the
    /// top of a skirt.
    pub fn edge(&self, i: usize, j: usize) -> Vec3 {
        self.at(self.under(i, j), [i, j])
    }

    /// Gives the triangle `tri` of the node, the last one added to `mesh` with its vertices
    /// `corners` at `own`, the shape the parent draws it with: where its three vertices lie on
    /// the parent, and the normal and the colour of the triangle of the parent that holds it.
    pub fn paint(&self, mesh: &mut FlatMesh, corners: [[usize; 2]; 3], own: [Vec3; 3], tri: Tri) {
        let over = self.over(tri);
        let shifts = [0, 1, 2].map(|k| self.at(over, corners[k]) - own[k]);
        mesh.morph(&shifts, Some(self.normal(over)), self.colour(over));
    }
}
