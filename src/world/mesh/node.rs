//! Coarse quadtree nodes: terrain-only meshes with a flat sea, at any level of a face, or the banded deck
//! of a planet without ground.

use std::f64::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::bands;
use super::fill::{fill_to, unbounded};
use super::frame::Frame;
use super::morph::{Morph, Relief};
use super::normals::normals;
use super::paint::site;
use super::patch::Patch;
use super::smooth::SmoothMesh;
use super::span::Span;
use super::style::Style;
use super::tune::{
    FIELD, NEAREST, NODE_CELL, PIXEL_ERROR, READ_CELLS, READ_LEVEL, ROUGHNESS, ROWS, SKIRT_FLOOR,
};
use crate::world::globe::ChunkId;
use crate::world::lands::Verdure;
use crate::world::scatter::Spread;
use crate::world::shapes::FlatMesh;
use crate::world::{CHUNK_SIZE, Terrain};

/// Points along one side of the lattice on which a node reads how thick its turf grows.
const LATTICE: usize = 5;

/// Adds the terrain of quadtree node `id`, cut into `n` cells per side, to `mesh` in `frame` as flat
/// triangles, each in the mean colour of its corners: the soup the far ball and the far mesh are baked
/// from, drawn from the same smooth ground as the node meshes of the world.
///
/// `terrain` must be the face chart view of the face of the node. Every node gets a flat sea, and
/// skirts when `skirts` is set. On a planet without ground it is the banded deck instead.
pub fn fill_node(
    mesh: &mut FlatMesh,
    terrain: &Terrain,
    node: (ChunkId, usize),
    frame: &Frame,
    skirts: bool,
) {
    let mut smooth = SmoothMesh::default();
    fill_morphing(&mut smooth, terrain, node, (frame, None), skirts);
    smooth.flatten(mesh);
}

/// Adds the terrain of a quadtree node to `mesh` as smooth shared vertices, and gives every vertex the
/// shape `morph`, when there is one, draws it with on the parent of the node. Returns the relief it
/// drew, for the children of the node to morph to. A deck never morphs and has no relief.
///
/// A node whose vertices lie farther apart than a river is wide reads no flow and no pond, and one
/// coarser than the region grids reads the bare land, see [`crate::world::globe::Grain`]. From
/// [`READ_LEVEL`] levels over the leaves a node reads the ground as if cut into [`READ_CELLS`] cells
/// at most, whatever cells it draws.
pub(super) fn fill_morphing(
    mesh: &mut SmoothMesh,
    terrain: &Terrain,
    (id, n): (ChunkId, usize),
    (frame, morph): (&Frame, Option<&Morph>),
    skirts: bool,
) -> Option<Relief> {
    let sparse = terrain.globe().leaf_level() >= id.level + READ_LEVEL;
    let read = [n, n.min(READ_CELLS)][usize::from(sparse)];
    let terrain = &terrain.spaced(spacing(terrain, id, read));
    let span = Span::node(terrain, id, n);
    let coarse = Style::coarse(span.step(), terrain.globe().lands());
    let skirt = |relief: f32| [0.0, skirt_depth(terrain, (id, n), relief)][usize::from(skirts)];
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
    let lit = normals(&span, &patch, frame, (style.floor, None));
    let corners = (span.chart(0, 0, 0.0), span.chart(span.n, span.n, 0.0));
    let spread = Spread::over(terrain, corners, LATTICE);
    let thick = spread.as_ref().map(|s| move |w: Vec2| s.at(w));
    let thick = thick.as_ref().map(|t| t as &dyn Fn(Vec2) -> f32);
    let site_at = |i: usize, j: usize| site(terrain, &span, (i, j), thick);
    let shape = (&patch, lit.as_slice(), morph);
    let colours = fill_to(
        mesh,
        shape,
        (style, None),
        (&site_at, &|_: usize, _: usize| false, &unbounded),
    );
    Some(Relief::of(frame, &patch, lit, colours))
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

/// Returns the cells along one side of the mesh of a node `above` levels above the leaves: as many as
/// keep the height error of the node under [`PIXEL_ERROR`] pixels on the screen, in a power of two,
/// with cells no narrower than [`NODE_CELL`]. The quadtree keeps every node about [`NEAREST`] of its
/// widths from the eye or farther, where one pixel of the [`ROWS`] of the image spans the width over
/// `ROWS / (2 tan(FIELD / 2) NEAREST)`; a cell of `width / n` misses the ground by [`ROUGHNESS`] of
/// its width, so `n` must reach `ROUGHNESS ROWS / (2 tan(FIELD / 2) NEAREST PIXEL_ERROR)` at every level.
pub fn node_cells(above: u8) -> usize {
    let wide = CHUNK_SIZE * (1u64 << above.min(40)) as f32;
    let finest = (wide / NODE_CELL).min(4096.0) as usize;
    let pixel = 2.0 * (FIELD * 0.5).tan() * NEAREST / ROWS;
    let screen = (ROUGHNESS / (pixel * PIXEL_ERROR)).ceil() as usize;
    finest.min(screen.next_power_of_two()).max(1)
}

/// Returns the cells along one side of the mesh of quadtree node `id` of the planet of `terrain`.
pub fn cells_of(terrain: &Terrain, id: ChunkId) -> usize {
    match terrain.globe().has_ground() {
        true => node_cells(terrain.globe().leaf_level().saturating_sub(id.level)),
        false => bands::CELLS,
    }
}
