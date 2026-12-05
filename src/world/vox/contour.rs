//! Dual contouring of one brick: one vertex in each cell the surface crosses, placed on the planes of
//! its crossings, and one quad across each lattice edge the surface crosses. Vertices are shared by the
//! quads around them, and a cell two neighbouring bricks both read gets the same vertex in both.

use bevy::prelude::*;

use super::brick::{matter, origin};
use super::grid::{Field, Grid};
use super::op::span;
use super::qef::place;
use super::tune::BRICK;

/// The surface of one brick in lattice cells of its region.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lattice {
    /// Position of each vertex, in cells from the low corner of the region.
    pub at: Vec<Vec3>,
    /// Material of each vertex.
    pub stuff: Vec<u8>,
    /// Whether each vertex lies on the seam with the height field around the footprint.
    pub seam: Vec<bool>,
    /// Triangles, wound counter-clockwise seen from the air.
    pub tris: Vec<[u32; 3]>,
}

/// The twelve edges of a cell, as offsets of their two ends from its low corner.
const EDGES: [(IVec3, IVec3); 12] = [
    (IVec3::new(0, 0, 0), IVec3::new(1, 0, 0)),
    (IVec3::new(0, 1, 0), IVec3::new(1, 1, 0)),
    (IVec3::new(0, 0, 1), IVec3::new(1, 0, 1)),
    (IVec3::new(0, 1, 1), IVec3::new(1, 1, 1)),
    (IVec3::new(0, 0, 0), IVec3::new(0, 1, 0)),
    (IVec3::new(1, 0, 0), IVec3::new(1, 1, 0)),
    (IVec3::new(0, 0, 1), IVec3::new(0, 1, 1)),
    (IVec3::new(1, 0, 1), IVec3::new(1, 1, 1)),
    (IVec3::new(0, 0, 0), IVec3::new(0, 0, 1)),
    (IVec3::new(1, 0, 0), IVec3::new(1, 0, 1)),
    (IVec3::new(0, 1, 0), IVec3::new(0, 1, 1)),
    (IVec3::new(1, 1, 0), IVec3::new(1, 1, 1)),
];

/// Unit steps along x, y and z.
const AXES: [IVec3; 3] = [IVec3::X, IVec3::Y, IVec3::Z];

/// Returns the slope of the distance of `grid` at lattice point `p`, in steps per cell.
fn gradient(grid: &Grid, p: IVec3) -> Vec3 {
    let step = |axis: IVec3| {
        let (up, down) = (grid.at(p + axis).0, grid.at(p - axis).0);
        (f32::from(up) - f32::from(down)) * 0.5
    };
    Vec3::new(step(IVec3::X), step(IVec3::Y), step(IVec3::Z))
}

/// Returns the vertex of cell `c` and its material, or nothing when the surface does not cross it.
///
/// A cell no op changed takes the corner of the ground it starts from over its high corner, with the
/// colour of the top: the cells around a lattice edge then make a square of the 2 m triangles, so the
/// undug top is the height field the chunk mesh draws, its triangles in the planes of the 2 m ones.
/// Elsewhere the vertex sits on the planes of the crossings, with the material of the solid corner
/// nearest the surface.
fn vertex(field: &dyn Field, grid: &Grid, c: IVec3) -> Option<(Vec3, u8)> {
    let solid = span(c, c + IVec3::ONE)
        .filter(|p| grid.at(*p).0 < 0)
        .count();
    if solid == 0 || solid == 8 {
        return None;
    }
    let (mut points, mut normals) = (Vec::with_capacity(6), Vec::with_capacity(6));
    for (a, b) in EDGES {
        let (da, db) = (grid.at(c + a).0, grid.at(c + b).0);
        if (da < 0) == (db < 0) {
            continue;
        }
        let t = f32::from(da) / (f32::from(da) - f32::from(db));
        let normal = gradient(grid, c + a).lerp(gradient(grid, c + b), t);
        let away = if da < 0 { b - a } else { a - b };
        points.push(a.as_vec3().lerp(b.as_vec3(), t));
        normals.push(normal.normalize_or(away.as_vec3()));
    }
    if grid.kept(field, c) {
        let (x, z) = ((c.x + 1) as f32, (c.z + 1) as f32);
        return Some((Vec3::new(x, field.floor(x, z), z), matter::TOP));
    }
    let solid = span(c, c + IVec3::ONE)
        .map(|p| grid.at(p))
        .filter(|(d, _)| *d < 0);
    let stuff = solid
        .max_by_key(|(d, _)| *d)
        .map_or(matter::TOP, |(_, m)| m);
    Some((c.as_vec3() + place(&points, &normals), stuff))
}

/// Returns true when brick `brick` makes the quad across the edge from lattice point `p` along `axis`:
/// the edge starts inside the brick, or lies on its high side where the column beyond is not drawn.
fn owns(field: &dyn Field, brick: IVec3, p: IVec3, axis: usize) -> bool {
    let local = p - origin(brick);
    let side = |h: usize| {
        let inside = (0..BRICK).contains(&local[h]);
        let beyond = brick.xz() + if h == 0 { IVec2::X } else { IVec2::Y };
        inside || (local[h] == BRICK && axis != h && !field.open(beyond))
    };
    (0..BRICK).contains(&local.y) && side(0) && side(2)
}

/// Returns the four cells around the edge from lattice point `p` along `axis`, in the order that winds
/// the quad counter-clockwise around the axis.
fn around(p: IVec3, axis: usize) -> [IVec3; 4] {
    let (u, v) = (AXES[(axis + 1) % 3], AXES[(axis + 2) % 3]);
    [p - u - v, p - v, p, p - u]
}

/// Builds the surface of brick `brick` of `field`.
pub fn contour(field: &dyn Field, brick: IVec3) -> Lattice {
    let grid = Grid::read(field, brick);
    let low = origin(brick) - IVec3::ONE;
    let mut lattice = Lattice::default();
    let mut ids = vec![u32::MAX; Grid::CELLS.pow(3) as usize];
    for c in span(low, low + IVec3::splat(BRICK + 1)) {
        if let Some((at, stuff)) = vertex(field, &grid, c) {
            ids[grid.cell(c)] = lattice.at.len() as u32;
            let (at, seam) = snap(field, brick, (c, at));
            lattice.at.push(at);
            lattice.stuff.push(stuff);
            lattice.seam.push(seam);
        }
    }
    for p in span(origin(brick), origin(brick) + IVec3::splat(BRICK)) {
        for axis in 0..3 {
            quad(&mut lattice, (&grid, &ids), (p, axis), field, brick);
        }
    }
    lattice
}

/// Adds the quad across the edge from lattice point `p` along `axis` when the surface crosses it and the
/// brick owns it, split on the diagonal the 2 m triangles take and without the triangles that cells laid
/// on one corner fold flat.
fn quad(
    lattice: &mut Lattice,
    (grid, ids): (&Grid, &[u32]),
    (p, axis): (IVec3, usize),
    field: &dyn Field,
    brick: IVec3,
) {
    let (from, to) = (grid.at(p).0 < 0, grid.at(p + AXES[axis]).0 < 0);
    if from == to || !owns(field, brick, p, axis) {
        return;
    }
    let corners = around(p, axis).map(|c| ids[grid.cell(c)]);
    if corners.contains(&u32::MAX) {
        return;
    }
    let [a, b, c, d] = corners;
    let at = |i: u32| lattice.at[i as usize];
    let area = |[a, b, c]: [u32; 3]| (at(b) - at(a)).cross(at(c) - at(a)).length_squared();
    let wound = |[a, b, c]: [u32; 3]| if to { [a, c, b] } else { [a, b, c] };
    let split = [[a, b, d], [b, c, d]]
        .into_iter()
        .filter(|tri| area(*tri) > 1e-10);
    lattice.tris.extend(split.map(wound));
}

/// Returns vertex `at` of cell `c`, moved onto the seam when the column of the cell is not drawn: held
/// to the column of the brick and laid on the height field there.
fn snap(field: &dyn Field, brick: IVec3, (c, at): (IVec3, Vec3)) -> (Vec3, bool) {
    if field.open(c.xz().div_euclid(IVec2::splat(BRICK))) {
        return (at, false);
    }
    let low = origin(brick).xz().as_vec2();
    let xz = at.xz().clamp(low, low + Vec2::splat(BRICK as f32));
    (Vec3::new(xz.x, field.floor(xz.x, xz.y), xz.y), true)
}
