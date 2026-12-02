//! The parent of a coarse node, read over the node alone: what the mesh of the node morphs to.
//!
//! The quarter of the parent is read exactly as [`super::node::fill_node`] reads the whole parent: the
//! same view, the same spacing, the same lattice and the same cells, so a node drawn at factor 1 and
//! its parent drawn in its place show the same triangles in the same colours. Keep the two in step.

use bevy::prelude::*;

use super::dithered;
use super::frame::Frame;
use super::morph::Morph;
use super::node::{LATTICE, cells_of, fill_morphing, node_frame, spacing};
use super::patch::Patch;
use super::span::Span;
use super::style::{Style, tone};
use super::tris::{Cell, shade};
use crate::world::Terrain;
use crate::world::globe::ChunkId;
use crate::world::globe::quadtree::parent;
use crate::world::lands::Verdure;
use crate::world::scatter::Spread;
use crate::world::shapes::FlatMesh;

/// Returns the colours of the two triangles of cell `(i, j)` of `patch` over `ground`, toned as the
/// cell `named` of its node is.
fn pair(
    patch: &Patch,
    (i, j): (usize, usize),
    named: [usize; 2],
    style: &Style,
    ground: Cell,
) -> [[f32; 4]; 2] {
    let halves = [
        [[i, j], [i, j + 1], [i + 1, j]],
        [[i + 1, j], [i, j + 1], [i + 1, j + 1]],
    ];
    [0, 1].map(|half| {
        let toned = if style.toned {
            tone(named[0], named[1], half)
        } else {
            1.0
        };
        shade(patch, halves[half], (style, None), (ground, half, toned)).0
    })
}

/// Returns the colours of the two triangles of every cell of `patch`, the part `span` of the node
/// `whole`, as the mesh of that node paints them.
fn colours(
    terrain: &Terrain,
    (whole, span): (&Span, &Span),
    patch: &Patch,
    style: &Style,
) -> Vec<[[f32; 4]; 2]> {
    let corners = (whole.chart(0, 0, 0.0), whole.chart(whole.n, whole.n, 0.0));
    let spread = Spread::over(terrain, corners, LATTICE);
    let thick = spread.as_ref().map(|s| move |w: Vec2| s.at(w));
    let thick = thick.as_ref().map(|t| t as &dyn Fn(Vec2) -> f32);
    let n = patch.cells();
    let cells = (0..n).flat_map(|i| (0..n).map(move |j| (i, j)));
    cells
        .map(|(i, j)| {
            let named = [i + span.first[0], j + span.first[1]];
            let ground = dithered(terrain, span, (i, j), thick);
            pair(patch, (i, j), named, style, ground)
        })
        .collect()
}

/// Returns the shape node `id`, cut into `n` cells per side and stored in `frame`, takes on its
/// parent: the quarter of the parent over it, read in `over`, the face chart view the parent is
/// built in. Nothing for a whole face, for a deck, and for a node whose parent draws its ground
/// on the very same grid, which has nothing to morph.
fn shape(over: &Terrain, (id, n): (ChunkId, usize), frame: &Frame) -> Option<Morph> {
    let up = parent(id).filter(|_| over.globe().has_ground())?;
    let across = cells_of(over, up);
    let cells = across / 2;
    if cells == 0 || n % cells != 0 || n / cells < 2 {
        return None;
    }
    let terrain = &over.spaced(spacing(over, up, across));
    let whole = Span::node(terrain, up, across);
    let span = whole.counted_from([id.x, id.y].map(|c| (c & 1) as usize * cells));
    let heights: Vec<Vec<f32>> = (0..=cells)
        .map(|i| (0..=cells).map(|j| span.height(i, j)).collect())
        .collect();
    let coarse = Style::coarse(span.step(), terrain.globe().lands());
    let style = coarse.grown(span.step(), Verdure::of(terrain, span.center()));
    let patch = Patch::new(&span, frame, &heights, style.floor);
    Some(Morph {
        ratio: n / cells,
        cells,
        points: patch.positions().to_vec(),
        colours: colours(terrain, (&whole, &span), &patch, &style),
    })
}

/// Builds the terrain-only mesh of quadtree node `id`, with the cells per side of [`cells_of`]. With
/// `over`, the face chart view its parent is built in, the mesh carries the shape of the parent as
/// its morph target, see [`Morph`].
pub fn morphing_mesh(terrain: &Terrain, over: Option<&Terrain>, id: ChunkId) -> Mesh {
    let mut mesh = FlatMesh::default();
    let frame = node_frame(terrain, id);
    let node = (id, cells_of(terrain, id));
    let morph = over.and_then(|over| shape(over, node, &frame));
    fill_morphing(&mut mesh, terrain, node, (&frame, morph.as_ref()), true);
    mesh.into_mesh()
}

/// Builds the terrain-only mesh of quadtree node `id` with no morph target.
#[cfg(test)]
pub fn node_mesh(terrain: &Terrain, id: ChunkId) -> Mesh {
    morphing_mesh(terrain, None, id)
}
