//! The parent of a coarse node over the node alone: what the mesh of the node morphs to.
//!
//! The parent keeps the relief it drew, see [`Relief`]. A child takes the quarter that covers it out
//! of that relief and reads nothing from the planet for it, so morphing costs a node no ground
//! sample, and a node drawn at factor 1 shows the very vertices and colours its parent shows.

use bevy::prelude::*;

use super::frame::Frame;
use super::morph::{Morph, Relief};
use super::node::{cells_of, fill_morphing, node_cells, node_frame};
use super::smooth::SmoothMesh;
use crate::world::Terrain;
use crate::world::globe::ChunkId;

/// Returns the shape node `id`, cut into `n` cells per side and stored in `frame`, takes on its
/// parent: the quarter over it of `over`, the relief its parent drew. Nothing for a node whose
/// parent draws its ground on the very same grid, which has nothing to morph.
fn shape(over: &Relief, (id, n): (ChunkId, usize), frame: &Frame) -> Option<Morph> {
    let cells = over.cells / 2;
    if cells == 0 || n % cells != 0 || n / cells < 2 {
        return None;
    }
    let first = [id.x, id.y].map(|c| (c & 1) as usize * cells);
    let grid = (0..=cells).flat_map(move |a| (0..=cells).map(move |b| (a, b)));
    let index = |(a, b): (usize, usize)| (first[0] + a) * (over.cells + 1) + first[1] + b;
    let point =
        |k: usize| frame.local(over.frame.origin + over.frame.rot * over.points[k].as_dvec3());
    let normal = |k: usize| frame.turn(over.frame.rot * over.normals[k].as_dvec3());
    let picked: Vec<usize> = grid.map(index).collect();
    Some(Morph {
        ratio: n / cells,
        cells,
        points: picked.iter().map(|k| point(*k)).collect(),
        normals: picked.iter().map(|k| normal(*k)).collect(),
        colours: picked.iter().map(|k| over.colours[*k]).collect(),
    })
}

/// Returns true when the children of node `id`, cut into `n` cells per side, are drawn with more
/// cells than the quarter of it that covers them, and so morph to it: its relief is worth keeping.
fn kept(terrain: &Terrain, (id, n): (ChunkId, usize)) -> bool {
    let globe = terrain.globe();
    let below = globe.leaf_level().checked_sub(id.level + 1);
    let kids = below.filter(|_| globe.has_ground()).map(node_cells);
    kids.is_some_and(|kids| n >= 2 && kids % (n / 2) == 0 && kids / (n / 2) >= 2)
}

/// Builds the terrain-only mesh of quadtree node `id`, with the cells per side of [`cells_of`]. With
/// `over`, the relief its parent drew, the mesh carries the shape of the parent in its parent
/// attributes, see [`Morph`] and [`super::parent`]. Returns with it the relief of the node when its
/// own children morph to it.
pub fn morphing_mesh(
    terrain: &Terrain,
    over: Option<&Relief>,
    id: ChunkId,
) -> (Mesh, Option<Relief>) {
    let mut mesh = SmoothMesh::default();
    let frame = node_frame(terrain, id);
    let node = (id, cells_of(terrain, id));
    let morph = over.and_then(|over| shape(over, node, &frame));
    let drawn = fill_morphing(&mut mesh, terrain, node, (&frame, morph.as_ref()), true);
    (mesh.into_mesh(), drawn.filter(|_| kept(terrain, node)))
}

/// Builds the terrain-only mesh of quadtree node `id` with no parent shape.
#[cfg(test)]
pub fn node_mesh(terrain: &Terrain, id: ChunkId) -> Mesh {
    morphing_mesh(terrain, None, id).0
}
