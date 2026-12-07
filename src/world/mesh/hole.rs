//! Chunk meshes with holes: the finest mesh leaves out the cells a cave mouth opens and the brick
//! columns a dug region draws in place of the height field.

use bevy::prelude::*;

use super::fill::fill_to;
use super::frame::Frame;
use super::normals::{Dug, normals};
use super::paint::{Site, site};
use super::smooth::SmoothMesh;
use super::style::Style;
use super::{GRID_POINTS, Lod, Patch, Span, cover, patch_above, wrap};
use crate::world::caves::plan::portal_in_chunk;
use crate::world::caves::{rockiness, skirt_room};
use crate::world::lands::Verdure;
use crate::world::vox::cuts_cell;
use crate::world::{CHUNK_SIZE, Terrain};

/// Metres between two places read for a cave under a skirt along each edge it hangs from: under the
/// slack kept around a cave, so no tube passes between two reads.
const SKIRT_READ: f32 = 0.5;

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

/// Returns how many metres the skirt of `patch`, the grid of `span` in `terrain`, may hang under edge
/// vertex `(i, j)` and stay out of every cave under it, see [`skirt_room`]: the least room read along
/// every edge to its neighbours. The bottom of a skirt runs straight between two vertices, so a skirt
/// hung no deeper at either end than the room anywhere between them stays out of the cave all along.
fn hung<'a>(
    terrain: &Terrain,
    span: &'a Span,
    patch: &'a Patch,
) -> impl Fn(usize, usize) -> f32 + 'a {
    let room = skirt_room(terrain, span.center());
    let (n, split) = (
        patch.cells() as i64,
        (span.step() / SKIRT_READ).ceil() as usize,
    );
    move |i, j| {
        let ways =
            [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(di, dj)| (i as i64 + di, j as i64 + dj));
        let ends = ways
            .into_iter()
            .filter(|(a, b)| (0..=n).contains(a) && (0..=n).contains(b));
        let reads = ends.flat_map(|(a, b)| (0..=split).map(move |k| ((a as usize, b as usize), k)));
        let room_at = |((a, b), k): ((usize, usize), usize)| {
            let t = k as f32 / split as f32;
            let at = span.chart(i, j, 0.0).lerp(span.chart(a, b, 0.0), t);
            room(
                at,
                patch.height(i, j) + (patch.height(a, b) - patch.height(i, j)) * t,
            )
        };
        reads.map(room_at).fold(f32::INFINITY, f32::min)
    }
}

/// Returns the ground at each vertex of `span`, the grid of chunk `coord` of `terrain`, see [`site`],
/// with how thick the turf grows from `thick` and the share of bare rock it takes at the lip of a
/// cave mouth in the chunk, see [`rockiness`].
fn sited<'a>(
    terrain: &'a Terrain,
    coord: IVec2,
    span: &'a Span,
    thick: Option<&'a dyn Fn(Vec2) -> f32>,
) -> impl Fn(usize, usize) -> Site + 'a {
    let portal = portal_in_chunk(terrain, coord);
    move |i, j| Site {
        rock: portal
            .as_ref()
            .map_or(0.0, |p| rockiness(p, span.chart(i, j, 0.0))),
        ..site(terrain, span, (i, j), thick)
    }
}

/// Returns the vertices of chunk `coord` at `heights`, the grid of `span` drawn in `style`, and their
/// smooth normals, which read the ground one step past the edges less what `dug` took out there.
fn shaped(
    terrain: &Terrain,
    (coord, heights): (IVec2, &[Vec<f32>]),
    (span, style): (&Span, &Style),
    dug: Option<Dug>,
) -> (Patch, Vec<Vec3>) {
    let patch = patch_above(terrain, coord, heights, style.floor);
    let frame = Frame::at(terrain, span.center());
    let lit = normals(span, &patch, &frame, (style.floor, dug));
    (patch, lit)
}

/// Builds the smooth mesh of chunk `coord` from `heights` sampled at the stride of `lod`, leaving out at
/// the finest level the cells of a cave mouth and of footprint `foot`, its skirts kept out of every
/// cave under it. Its normals read the ground one step past its edges less what `dug` took out there,
/// so they match the dug neighbour on that side.
fn drawn(
    terrain: &Terrain,
    coord: IVec2,
    heights: &[Vec<f32>],
    lod: Lod,
    (foot, dug): (u64, Option<Dug>),
) -> SmoothMesh {
    let span = Span::leaf(terrain, coord, (GRID_POINTS - 1) / lod.stride());
    let lands = terrain.globe().lands();
    let style = Style::chunk(lod, span.step(), lands);
    let style = style.grown(span.step(), Verdure::of(terrain, span.center()));
    let (patch, lit) = shaped(terrain, (coord, heights), (&span, &style), dug);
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
    let room = hung(terrain, &span, &patch);
    let site_at = sited(terrain, coord, &span, thick);
    let mut mesh = SmoothMesh::default();
    fill_to(
        &mut mesh,
        (&patch, &lit, None),
        (style, turf),
        (&site_at, &holed, &room),
    );
    mesh
}

/// Builds the mesh of chunk `coord` from `heights` sampled at the stride of `lod`, leaving out at the
/// finest level the cells of a cave mouth and of footprint `foot`, with normals that read the ground
/// past its edges less the digs `dug` gives, when given. Every level but the finest draws a flat sea
/// over the sea bed, like a coarse node, see [`Style::chunk`].
pub fn chunk_mesh_cut(
    terrain: &Terrain,
    coord: IVec2,
    heights: &[Vec<f32>],
    lod: Lod,
    (foot, dug): (u64, Option<Dug>),
) -> Mesh {
    drawn(terrain, coord, heights, lod, (foot, dug)).into_mesh()
}
