//! Geomorphing: the shape a coarse node takes on the grid of its parent, so that the four children
//! of a node can turn into it, and it into them, with nothing moving on the screen.
//!
//! A node is drawn with more cells than the quarter of its parent that covers it, and every triangle
//! of the node lies whole inside one triangle of that quarter. The parent draws a point of its
//! triangle at the blend of its three corners, position, normal and colour alike, by the weights of
//! the point. Each vertex of the node keeps that blend as the shape it morphs to, so at factor 1 the
//! node is drawn exactly as its parent draws that ground, light and colour included.

use bevy::prelude::*;

use super::frame::Frame;
use super::patch::Patch;
use super::smooth::Toward;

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
    /// The normals of the vertices, in the frame, in the same order.
    pub(super) normals: Vec<Vec3>,
    /// The colours of the vertices, in the same order.
    pub(super) colours: Vec<[f32; 4]>,
}

impl Relief {
    /// Returns the relief of a node drawn from `patch` in `frame` with the vertex normals `normals`
    /// and the vertex colours `colours`.
    pub(super) fn of(
        frame: &Frame,
        patch: &Patch,
        normals: Vec<Vec3>,
        colours: Vec<[f32; 4]>,
    ) -> Self {
        Self {
            frame: *frame,
            cells: patch.cells(),
            points: patch.positions().to_vec(),
            normals,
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
    /// The normals of those vertices, in the same order.
    pub(super) normals: Vec<Vec3>,
    /// The colours of those vertices, in the same order.
    pub(super) colours: Vec<[f32; 4]>,
}

impl Morph {
    /// Returns a triangle of the parent that holds vertex `(i, j)` of the node.
    pub fn under(&self, i: usize, j: usize) -> Tri {
        let last = self.cells.saturating_sub(1);
        let (a, b) = ((i / self.ratio).min(last), (j / self.ratio).min(last));
        let past = (i - a * self.ratio) + (j - b * self.ratio) > self.ratio;
        (a, b, usize::from(past))
    }

    /// Returns the three vertices of the parent, as indices into its vertices, that the parent blends
    /// to draw vertex `(i, j)` of the node, and the weight of each.
    pub fn weights(&self, i: usize, j: usize) -> [(usize, f32); 3] {
        let (a, b, half) = self.under(i, j);
        let corner = |da: usize, db: usize| (a + da) * (self.cells + 1) + b + db;
        let u = i as f32 / self.ratio as f32 - a as f32;
        let v = j as f32 / self.ratio as f32 - b as f32;
        match half {
            0 => [
                (corner(0, 0), 1.0 - u - v),
                (corner(1, 0), u),
                (corner(0, 1), v),
            ],
            _ => [
                (corner(1, 1), u + v - 1.0),
                (corner(0, 1), 1.0 - u),
                (corner(1, 0), 1.0 - v),
            ],
        }
    }

    /// Returns the shape the parent draws vertex `(i, j)` of the node with, the vertex lying at `own`
    /// with the normal `normal`: where it lies, the normal and the colour, each the blend of the three
    /// vertices of the parent around it.
    pub fn toward(&self, (i, j): (usize, usize), own: Vec3, normal: Vec3) -> Toward {
        let blend = self.weights(i, j);
        let at = blend
            .iter()
            .map(|(k, w)| self.points[*k] * *w)
            .sum::<Vec3>();
        let lit = blend
            .iter()
            .map(|(k, w)| self.normals[*k] * *w)
            .sum::<Vec3>();
        let colour = blend
            .iter()
            .map(|(k, w)| Vec4::from_array(self.colours[*k]) * *w)
            .sum::<Vec4>();
        Toward {
            shift: at - own,
            turn: lit - normal,
            colour: colour.to_array(),
        }
    }
}
