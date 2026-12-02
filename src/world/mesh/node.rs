//! Coarse quadtree nodes: terrain-only meshes with a flat sea, at any level of a face, or the banded deck
//! of a planet without ground.

use std::f64::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::bands;
use super::frame::Frame;
use super::morph::{Morph, Relief};
use super::patch::Patch;
use super::span::Span;
use super::style::Style;
use super::tris::fill_to;
use super::tune::{SKIRT_FLOOR, SPARSE_LEVELS};
use super::{GRID_POINTS, dithered};
use crate::world::Terrain;
use crate::world::globe::ChunkId;
use crate::world::lands::Verdure;
use crate::world::scatter::Spread;
use crate::world::shapes::FlatMesh;

/// Points along one side of the lattice on which a node reads how thick its turf grows.
const LATTICE: usize = 5;

/// Adds the terrain of quadtree node `id`, cut into `n` cells per side, to `mesh` in `frame`.
///
/// `terrain` must be the face chart view of the face of the node. Every node gets a flat sea, and
/// skirts when `skirts` is set. On a planet without ground it is the smooth banded deck instead. A node
/// whose vertices lie farther apart than a river is wide reads no flow and no pond, and one coarser than
/// the region grids reads the bare land, see [`crate::world::globe::Grain`].
pub fn fill_node(
    mesh: &mut FlatMesh,
    terrain: &Terrain,
    node: (ChunkId, usize),
    frame: &Frame,
    skirts: bool,
) {
    fill_morphing(mesh, terrain, node, (frame, None), skirts);
}

/// Adds the terrain of a quadtree node to `mesh` as [`fill_node`] does, and gives every vertex the
/// shape `morph`, when there is one, draws it with on the parent of the node. Returns the relief it
/// drew, for the children of the node to morph to. A deck never morphs and has no relief.
pub(super) fn fill_morphing(
    mesh: &mut FlatMesh,
    terrain: &Terrain,
    node: (ChunkId, usize),
    (frame, morph): (&Frame, Option<&Morph>),
    skirts: bool,
) -> Option<Relief> {
    let (id, n) = node;
    let terrain = &terrain.spaced(spacing(terrain, id, n));
    let span = Span::node(terrain, id, n);
    let coarse = Style::coarse(span.step(), terrain.globe().lands());
    let skirt = |relief: f32| [0.0, skirt_depth(terrain, node, relief)][usize::from(skirts)];
    if !terrain.globe().has_ground() {
        bands::fill(mesh, &span, frame, skirt(0.0));
        return None;
    }
    let heights = span.heights();
    let style = Style {
        skirt: skirt(relief(&heights, coarse.floor)),
        ..coarse.grown(span.step(), Verdure::of(terrain, span.center()))
    };
    let patch = Patch::new(&span, frame, &heights, style.floor);
    let spread = Spread::over(
        terrain,
        (span.chart(0, 0, 0.0), span.chart(span.n, span.n, 0.0)),
        LATTICE,
    );
    let thick = spread.as_ref().map(|s| move |w: Vec2| s.at(w));
    let thick = thick.as_ref().map(|t| t as &dyn Fn(Vec2) -> f32);
    let colours = fill_to(mesh, (&patch, morph), (style, None), &|i, j| {
        dithered(terrain, &span, (i, j), thick)
    });
    Some(Relief::of(frame, &patch, colours))
}

/// Returns the metres between two vertices of node `id` cut into `n` cells per side: the quarter turn of
/// its face shared evenly, so every node of a level reads the ground alike.
fn spacing(terrain: &Terrain, id: ChunkId, n: usize) -> f32 {
    let across = (1u64 << id.level) as f64 * n as f64;
    (terrain.globe().radius() * FRAC_PI_2 / across) as f32
}

/// Returns how deep in metres the skirts of node `id`, cut into `n` cells per side, whose drawn
/// heights span `relief` metres, hang. A gap along an edge is never deeper than the cell of the
/// coarsest neighbour the node can have, a node one or two levels up with its own cells, nor
/// deeper than the relief of the node and half its cell, since the neighbour's edge runs between
/// heights of the same ground; the skirt takes the lesser and [`SKIRT_FLOOR`] more. A node of an
/// orbit view, hundreds of kilometres wide, then hangs a skirt as deep as its hills, not its cells.
pub fn skirt_depth(terrain: &Terrain, (id, n): (ChunkId, usize), relief: f32) -> f32 {
    let leaf = terrain.globe().leaf_level();
    let up = |rise: u8| {
        let level = id.level.saturating_sub(rise);
        let node = ChunkId { level, ..id };
        spacing(terrain, node, node_cells(leaf.saturating_sub(level)))
    };
    let own = spacing(terrain, id, n);
    SKIRT_FLOOR + own.max(up(1)).max(up(2)).min(relief + own * 0.5)
}

/// Returns how many metres the drawn `heights` of a node span, none lower than `floor`.
fn relief(heights: &[Vec<f32>], floor: f32) -> f32 {
    let drawn = heights.iter().flatten().map(|h| h.max(floor));
    let (low, high) = drawn.fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), h| {
        (low.min(h), high.max(h))
    });
    (high - low).max(0.0)
}

/// Returns the frame the mesh of quadtree node `id` is stored in: the tangent frame at its middle.
pub fn node_frame(terrain: &Terrain, id: ChunkId) -> Frame {
    Frame::at(terrain, Span::node(terrain, id, 1).center())
}

/// Returns the cells along one side of the mesh of a node `above` levels above the leaves: the
/// leaves get the 8 m grid of a far detail chunk, coarser nodes twice and four times as many cells,
/// and the far nodes of [`SPARSE_LEVELS`] half and a quarter of that again.
pub fn node_cells(above: u8) -> usize {
    let cells = (GRID_POINTS - 1) >> 2u8.saturating_sub(above);
    let sparse = usize::from(above >= SPARSE_LEVELS.0) + usize::from(above >= SPARSE_LEVELS.1);
    cells >> sparse
}

/// Returns the cells along one side of the mesh of quadtree node `id` of the planet of `terrain`.
pub fn cells_of(terrain: &Terrain, id: ChunkId) -> usize {
    match terrain.globe().has_ground() {
        true => node_cells(terrain.globe().leaf_level().saturating_sub(id.level)),
        false => bands::CELLS,
    }
}
