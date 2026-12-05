//! Smooth normals: each vertex of a terrain mesh is lit by the slope of the ground it is drawn from,
//! read by central differences on the grid of the mesh, not by the triangles around it.
//!
//! The differences reach one step past the edge of the mesh, into the vertices the neighbour on that
//! side draws. Both meshes then read the same four points around a shared edge vertex, in planet
//! space, and give it the same normal bit for bit: an edge shows no crease in the light.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::frame::Frame;
use super::patch::Patch;
use super::span::Span;

/// Returns how many metres a dig took out of the ground in a unit direction from the planet centre.
pub type Dug<'a> = &'a dyn Fn(DVec3) -> f32;

/// Returns the height vertex `(i, j)` of `span` is drawn at, also one step outside it: the height of
/// `patch` inside, and outside the ground height less what `dug` took out there, never under `floor`.
fn drawn(span: &Span, patch: &Patch, (floor, dug): (f32, Option<Dug>), (i, j): (i64, i64)) -> f32 {
    let n = patch.cells() as i64;
    if (0..=n).contains(&i) && (0..=n).contains(&j) {
        return patch.height(i as usize, j as usize);
    }
    let taken = dug.map_or(0.0, |dug| dug(span.dir_at(i, j)));
    (span.height_at(i, j) - taken).max(floor)
}

/// Returns the planet positions of the vertices of `span` and of the ring of vertices one step around
/// it, corners left out, row by row from `(-1, -1)` over `n + 3` columns, the corners at the origin.
fn ring(span: &Span, height: &dyn Fn(i64, i64) -> f32) -> Vec<DVec3> {
    let n = span.n as i64;
    let outside = |k: i64| k < 0 || k > n;
    (-1..=n + 1)
        .flat_map(|i| (-1..=n + 1).map(move |j| (i, j)))
        .map(|(i, j)| match outside(i) && outside(j) {
            true => DVec3::ZERO,
            false => span.point_at(i, j, height(i, j)),
        })
        .collect()
}

/// Returns the unit normal, in planet axes, of every vertex of `span` drawn at `height(i, j)`, vertex
/// `(i, j)` at index `i * (n + 1) + j`: the cross product of the central differences along both grid
/// lines, turned away from the planet centre.
pub(super) fn planet_normals(span: &Span, height: &dyn Fn(i64, i64) -> f32) -> Vec<DVec3> {
    let n = span.n;
    let points = ring(span, height);
    let at = |i: usize, j: usize| points[i * (n + 3) + j];
    let normal = |(i, j): (usize, usize)| {
        let along = at(i + 2, j + 1) - at(i, j + 1);
        let across = at(i + 1, j + 2) - at(i + 1, j);
        let raw = along.cross(across);
        let up = span.dir(i, j);
        match raw.dot(up) < 0.0 {
            true => -raw.normalize_or(up),
            false => raw.normalize_or(up),
        }
    };
    (0..=n)
        .flat_map(|i| (0..=n).map(move |j| (i, j)))
        .map(normal)
        .collect()
}

/// Returns the unit normal of every vertex of `patch`, the vertices of `span` in `frame` drawn no
/// lower than `floor`, in frame axes: see [`planet_normals`]. Past the edge of the patch the ground
/// is read with the digs `dug` takes out, so a chunk agrees with its dug neighbour.
pub(super) fn normals(
    span: &Span,
    patch: &Patch,
    frame: &Frame,
    look: (f32, Option<Dug>),
) -> Vec<Vec3> {
    let height = |i: i64, j: i64| drawn(span, patch, look, (i, j));
    planet_normals(span, &height)
        .into_iter()
        .map(|n| frame.turn(n).normalize_or(Vec3::Y))
        .collect()
}
