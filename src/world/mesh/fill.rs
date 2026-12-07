//! Filling a smooth terrain mesh: one shared vertex per grid point, with the smooth normal of the ground
//! and its own colour, two triangles per cell over them, and the skirts.

use bevy::prelude::*;

use super::morph::Morph;
use super::paint::{Site, paint, slope};
use super::patch::Patch;
use super::skirt;
use super::smooth::{SmoothMesh, Vertex};
use super::style::Style;
use crate::world::Surface;

/// Returns the wrapped chart position of a vertex and how thick the turf grows there.
pub type Turf<'a> = &'a dyn Fn(usize, usize) -> [f32; 3];

/// The ground of a mesh: its vertices, their normals, vertex `(i, j)` at `i * (cells + 1) + j`, and
/// the shape its node takes on its parent when it morphs to one.
pub type Shape<'a> = (&'a Patch, &'a [Vec3], Option<&'a Morph>);

/// What a mesh reads per vertex and per cell: the ground at each vertex, whether each cell is left
/// out, and the most metres a skirt may hang under each edge vertex.
pub type Sites<'a> = (
    &'a dyn Fn(usize, usize) -> Site,
    &'a dyn Fn(usize, usize) -> bool,
    &'a dyn Fn(usize, usize) -> f32,
);

/// Returns no bound on how deep a skirt hangs under any edge vertex: for a mesh with no cave under it.
pub fn unbounded(_: usize, _: usize) -> f32 {
    f32::INFINITY
}

/// Returns vertex `(i, j)` of `shape` painted from the ground `site` in `style`, with its turf and
/// the shape its parent draws it with. Only grass carries turf to the ground shader. At the lip of a
/// cave mouth its turf thins and its strata turn to bare rock by the share of rock of `site`.
fn vertex(
    (patch, normals, morph): Shape,
    (i, j): (usize, usize),
    (style, turf): (&Style, Option<Turf>),
    site: &Site,
) -> Vertex {
    let normal = normals[i * (patch.cells() + 1) + j];
    let at = patch.at(i, j);
    let thin = 1.0 - site.rock;
    let turf = turf
        .map(|turf| turf(i, j))
        .map(|[x, z, thick]| [x, z, thick * thin]);
    let shade = (patch.height(i, j), slope(normal, patch.up(i, j)));
    let (colour, strata, surface) = paint(site, shade, style, turf.map(|t| t[2]));
    let strata = std::array::from_fn(|k| strata[k] * thin + [site.rock, 0.0, 0.0, 0.0][k]);
    let grass = surface == Surface::Grass;
    Vertex {
        at,
        normal,
        colour,
        strata,
        turf: turf.map(|[x, z, thick]| [x, z, if grass { thick } else { 0.0 }]),
        toward: morph.map(|m| m.toward((i, j), at, normal)),
    }
}

/// Adds the vertices, triangles and skirts of a patch to `mesh`, asking `site_at(i, j)` for the ground
/// of each vertex, `holed(i, j)` whether cell `(i, j)` is left out, `room(i, j)` how deep the skirt
/// may hang under edge vertex `(i, j)`, at most as deep as the style hangs it, and `turf(i, j)`, when given, for
/// the wrapped chart position of each vertex and how thick the turf grows there. Gives every vertex
/// the shape the morph of the shape, when it has one, draws it with on the parent of its node: the
/// skirts move, turn and change colour with the edge they hang from. Returns the colour of every
/// vertex, vertex `(i, j)` at `i * (cells + 1) + j`.
pub fn fill_to(
    mesh: &mut SmoothMesh,
    shape: Shape,
    (style, turf): (Style, Option<Turf>),
    (site_at, holed, room): Sites,
) -> Vec<[f32; 4]> {
    let patch = shape.0;
    let n = patch.cells();
    let base = mesh.count();
    let mut colours = Vec::with_capacity((n + 1) * (n + 1));
    for (i, j) in (0..=n).flat_map(|i| (0..=n).map(move |j| (i, j))) {
        let made = vertex(shape, (i, j), (&style, turf), &site_at(i, j));
        colours.push(made.colour);
        mesh.push(made);
    }
    for corners in patch.triangles_kept(|i, j, _| !holed(i, j)) {
        mesh.tri(corners.map(|k| base + k));
    }
    if style.skirt > 0.0 {
        skirt::add(mesh, patch, base, &|i, j| style.skirt.min(room(i, j)));
    }
    colours
}

#[cfg(test)]
#[path = "tests_tris.rs"]
mod tests;
