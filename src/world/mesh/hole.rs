//! Chunk meshes with holes: the finest mesh leaves out the cells a cave mouth opens and the brick
//! columns a dug region draws in place of the height field.

use bevy::prelude::*;

use super::style::Style;
use super::tris::fill_to;
use super::{GRID_POINTS, Lod, Span, cover, dithered, patch_above, wrap};
use crate::world::caves::plan::portal_in_chunk;
use crate::world::lands::Verdure;
use crate::world::shapes::FlatMesh;
use crate::world::vox::cuts_cell;
use crate::world::{CHUNK_SIZE, Terrain};

/// Returns whether cell `(i, j)` of chunk `coord`, `step` chart units wide, is left out of its mesh at
/// level `lod`: only the finest level has holes, where a cave mouth opens or a footprint `foot` lies.
fn holes(
    terrain: &Terrain,
    coord: IVec2,
    lod: Lod,
    (step, foot): (f32, u64),
) -> impl Fn(usize, usize) -> bool {
    let near = lod == Lod::Near;
    let portal = near.then(|| portal_in_chunk(terrain, coord)).flatten();
    let origin = coord.as_vec2() * CHUNK_SIZE;
    move |i, j| {
        let mouth = portal.is_some_and(|p| p.cuts(origin, step, (i, j)));
        near && (mouth || cuts_cell(foot, step, (i, j)))
    }
}

/// Builds the flat mesh of chunk `coord` from `heights` sampled at the stride of `lod`, with a
/// per-triangle biome dither, leaving out at the finest level the cells of a cave mouth and of footprint
/// `foot`, and returns it with the colours of the two triangles of every cell, cell `(i, j)` at
/// `i * cells + j`, those left out included.
fn drawn(
    terrain: &Terrain,
    coord: IVec2,
    heights: &[Vec<f32>],
    lod: Lod,
    foot: u64,
) -> (FlatMesh, Vec<[[f32; 4]; 2]>) {
    let span = Span::leaf(terrain, coord, (GRID_POINTS - 1) / lod.stride());
    let lands = terrain.globe().lands();
    let style = Style::chunk(lod, span.step(), lands);
    let style = style.grown(span.step(), Verdure::of(terrain, span.center()));
    let patch = patch_above(terrain, coord, heights, style.floor);
    let mut mesh = FlatMesh::default();
    let (carpet, spread) = cover::of(terrain, coord, &span, lod);
    let chart = &span;
    let turf = carpet.as_ref().map(|carpet| {
        move |i: usize, j: usize| {
            let w = chart.chart(i, j, 0.0);
            let [x, z] = wrap(coord, w);
            [x, z, carpet.at(w)]
        }
    });
    let turf = turf
        .as_ref()
        .map(|t| t as &dyn Fn(usize, usize) -> [f32; 3]);
    let read = |w: Vec2| cover::at((&carpet, &spread), w);
    let thick = (carpet.is_some() || spread.is_some()).then_some(&read as &dyn Fn(Vec2) -> f32);
    let holed = holes(terrain, coord, lod, (span.step(), foot));
    let colours = fill_to(&mut mesh, (&patch, None), (style, turf), &|i, j| {
        let mut cell = dithered(terrain, &span, (i, j), thick);
        cell.hole = [holed(i, j); 2];
        cell
    });
    (mesh, colours)
}

/// Builds the mesh of chunk `coord` from `heights` sampled at the stride of `lod`, with a per-triangle
/// biome dither, leaving out at the finest level the cells of a cave mouth and of footprint `foot`.
/// Every level but the finest draws a flat sea over the sea bed, like a coarse node, see [`Style::chunk`].
pub fn chunk_mesh_cut(
    terrain: &Terrain,
    coord: IVec2,
    heights: &[Vec<f32>],
    lod: Lod,
    foot: u64,
) -> Mesh {
    drawn(terrain, coord, heights, lod, foot).0.into_mesh()
}

/// Returns the colours the finest mesh of chunk `coord` gives the two triangles of each 2 m cell over
/// its full grid of `heights`, cell `(i, j)` at `i * 32 + j`: what a region drawing that ground paints
/// it with.
pub fn chunk_colours(terrain: &Terrain, coord: IVec2, heights: &[Vec<f32>]) -> Vec<[[f32; 4]; 2]> {
    drawn(terrain, coord, heights, Lod::Near, 0).1
}
