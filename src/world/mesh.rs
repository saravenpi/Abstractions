//! Smooth terrain meshes: detail chunks and coarse quadtree nodes, stored in their own frame on the globe.

mod bands;
mod coarser;
mod cover;
mod fill;
mod frame;
mod hole;
mod lattice;
mod lod;
mod morph;
mod node;
mod normals;
mod paint;
mod parent;
mod patch;
mod read;
mod rings;
mod sample;
mod skirt;
mod smooth;
mod span;
mod style;
#[cfg(test)]
mod tests_bands;
#[cfg(test)]
mod tests_cost;
#[cfg(test)]
mod tests_edges;
#[cfg(test)]
mod tests_globe;
#[cfg(test)]
mod tests_morph;
#[cfg(test)]
mod tests_normals;
#[cfg(test)]
mod tests_parent;
#[cfg(test)]
mod tests_read;
#[cfg(test)]
mod tests_seams;
#[cfg(test)]
mod tests_sparse;
mod toward;
mod tune;

use bevy::prelude::*;

pub use self::coarser::morphing_mesh;
#[cfg(test)]
pub use self::coarser::node_mesh;
pub use self::frame::Frame;
pub use self::hole::chunk_mesh_cut;
pub use self::lod::{Lod, ring_distance, subsample};
pub use self::morph::Relief;
pub use self::node::{cells_of, fill_node, node_cells, node_frame};
pub use self::parent::parent_reach;
pub use self::patch::Patch;
pub use self::rings::Rings;
pub use self::smooth::{SmoothMesh, TERRAIN, Vertex, warm_samples};
pub use self::span::{Span, leaf_coord, leaf_node};
pub use self::toward::morph_toward;
use super::{CHUNK_SIZE, Terrain};

/// Distance between two terrain vertices.
pub const GRID_STEP: f32 = 2.0;

/// Number of vertices along one chunk edge.
pub const GRID_POINTS: usize = (CHUNK_SIZE / GRID_STEP) as usize + 1;

/// Period in metres of the turf noise of `turf.wesl`: a whole number of chunks.
pub const TURF_PERIOD: f32 = 256.0;

/// Samples ground heights at every `stride`-th grid vertex; the first index runs along `x`, the second along `z`.
pub fn chunk_heights(terrain: &Terrain, coord: IVec2, stride: usize) -> Vec<Vec<f32>> {
    Span::leaf(terrain, coord, (GRID_POINTS - 1) / stride).heights()
}

/// Returns the vertices of chunk `coord` at `heights`, in the frame of the chunk, none lower than `floor`.
fn patch_above(terrain: &Terrain, coord: IVec2, heights: &[Vec<f32>], floor: f32) -> Patch {
    let span = Span::leaf(terrain, coord, heights.len() - 1);
    let frame = Frame::at(terrain, span.center());
    Patch::new(&span, &frame, heights, floor)
}

/// Returns the vertices of chunk `coord` at `heights`, in the frame of the chunk.
pub fn chunk_patch(terrain: &Terrain, coord: IVec2, heights: &[Vec<f32>]) -> Patch {
    patch_above(terrain, coord, heights, f32::NEG_INFINITY)
}

/// Builds the mesh of chunk `coord` from `heights` sampled at the stride of `lod`, with no hole and no dig.
/// Every level but the finest draws a flat sea over the sea bed, like a coarse node.
#[cfg(test)]
pub fn chunk_mesh(terrain: &Terrain, coord: IVec2, heights: &[Vec<f32>], lod: Lod) -> Mesh {
    chunk_mesh_cut(terrain, coord, heights, lod, (0, None))
}

/// Returns chart position `w` of chunk `coord` wrapped for the turf noise: the chunk corner taken to its
/// place in a [`TURF_PERIOD`] metre tile, plus the offset of `w` from the corner. Neighbour chunks agree
/// on their shared edge, since the period is a whole number of chunks.
pub fn wrap(coord: IVec2, w: Vec2) -> [f32; 2] {
    let chunks = (TURF_PERIOD / CHUNK_SIZE) as i32;
    let corner = coord.as_vec2() * CHUNK_SIZE;
    let base =
        IVec2::new(coord.x.rem_euclid(chunks), coord.y.rem_euclid(chunks)).as_vec2() * CHUNK_SIZE;
    (base + w - corner).to_array()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neighbouring chunks agree on the heights of their shared edge.
    #[test]
    fn chunk_edges_match() {
        let t = Terrain::new(9);
        for (a, b) in [
            (IVec2::new(2, 3), IVec2::new(3, 3)),
            (IVec2::new(-1, -1), IVec2::new(-1, 0)),
        ] {
            let (ha, hb) = (chunk_heights(&t, a, 1), chunk_heights(&t, b, 1));
            let last = GRID_POINTS - 1;
            if a.x != b.x {
                assert!((0..=last).all(|j| ha[last][j] == hb[0][j]));
            } else {
                assert!((0..=last).all(|i| ha[i][last] == hb[i][0]));
            }
        }
    }

    /// Each level shares one vertex per grid point plus a skirt vertex under each point of every edge,
    /// and holds two triangles per cell plus eight skirt triangles per cell of edge length.
    #[test]
    fn mesh_vertices_per_level() {
        let t = Terrain::new(9);
        let full = chunk_heights(&t, IVec2::ZERO, 1);
        for lod in [Lod::Near, Lod::Mid, Lod::Far] {
            let heights = chunk_heights(&t, IVec2::ZERO, lod.stride());
            assert_eq!(heights, subsample(&full, lod.stride()));
            let n = (GRID_POINTS - 1) / lod.stride();
            let mesh = chunk_mesh(&t, IVec2::ZERO, &heights, lod);
            assert_eq!(mesh.count_vertices(), (n + 1) * (n + 1) + 4 * (n + 1));
            let indices = mesh.indices().expect("the mesh is indexed");
            assert_eq!(indices.len(), (n * n * 2 + n * 8) * 3);
        }
    }
}
