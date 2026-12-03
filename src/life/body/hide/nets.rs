//! Naive surface nets (Mikola Lysenko, 0fps 2012): one point in every cell the surface crosses, at
//! the mean of the crossings on its edges, and one quad across every crossed edge of the grid,
//! turned so its front faces out of the body.

use bevy::math::Vec3;

use super::grid::Grid;

/// A mesh drawn from a sampled field.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Net {
    /// Points in the body frame.
    pub points: Vec<Vec3>,
    /// Outward unit normals, one per point.
    pub normals: Vec<Vec3>,
    /// Three point indices per triangle, counter-clockwise seen from outside.
    pub corners: Vec<u32>,
}

/// Marks a cell that holds no point.
const NONE: u32 = u32::MAX;

/// Returns the mesh of the surface where `values`, sampled on `grid`, change sign.
pub fn mesh(grid: &Grid, values: &[f32]) -> Net {
    let mut net = Net::default();
    let mut cells = vec![NONE; values.len()];
    for (index, slot) in cells.iter_mut().enumerate() {
        if let Some((point, normal)) = vertex(grid, values, grid.at(index)) {
            *slot = net.points.len() as u32;
            net.points.push(point);
            net.normals.push(normal);
        }
    }
    for index in 0..values.len() {
        for axis in 0..3 {
            quad(
                grid,
                (values, &cells),
                (grid.at(index), axis),
                &mut net.corners,
            );
        }
    }
    net
}

/// Returns the offset in cells of corner `c` of a cell, one bit per axis.
fn offset(c: usize) -> Vec3 {
    Vec3::new((c & 1) as f32, (c >> 1 & 1) as f32, (c >> 2 & 1) as f32)
}

/// Returns the point and the normal of the cell whose lowest corner is `at`, or nothing when the
/// surface does not cross it.
fn vertex(grid: &Grid, values: &[f32], at: [usize; 3]) -> Option<(Vec3, Vec3)> {
    let inner = (0..3).all(|a| at[a] + 1 < grid.dims[a]);
    let mut corner = [0.0f32; 8];
    for (c, slot) in corner.iter_mut().enumerate().filter(|_| inner) {
        let o = [at[0] + (c & 1), at[1] + (c >> 1 & 1), at[2] + (c >> 2 & 1)];
        *slot = values[grid.index(o)];
    }
    let inside = corner.iter().filter(|v| **v < 0.0).count();
    if !inner || inside == 0 || inside == 8 {
        return None;
    }
    let mut sum = (Vec3::ZERO, 0.0f32);
    let mut slope = Vec3::ZERO;
    for c in 0..8 {
        slope += (offset(c) * 2.0 - Vec3::ONE) * corner[c];
        for e in [1, 2, 4].into_iter().map(|bit| c | bit).filter(|&e| e != c) {
            if let Some(p) = crossing(&corner, c, e) {
                sum = (sum.0 + p, sum.1 + 1.0);
            }
        }
    }
    let point = grid.point(at) + sum.0 / sum.1.max(1.0) * grid.cell;
    Some((point, slope.normalize_or(Vec3::Y)))
}

/// Returns where on the edge from corner `c` to corner `e` of a cell the field `corner` crosses
/// zero, in cells from the lowest corner, or nothing when it does not.
fn crossing(corner: &[f32; 8], c: usize, e: usize) -> Option<Vec3> {
    let (a, b) = (corner[c], corner[e]);
    ((a < 0.0) != (b < 0.0)).then(|| {
        let t = a / (a - b);
        offset(c).lerp(offset(e), t)
    })
}

/// Adds the two triangles of the quad across the edge of `grid` from the corner `at` along `axis`
/// when the field `values` changes sign on it and the four cells around it hold points in `cells`.
fn quad(
    grid: &Grid,
    (values, cells): (&[f32], &[u32]),
    (at, axis): ([usize; 3], usize),
    out: &mut Vec<u32>,
) {
    let mut next = at;
    next[axis] += 1;
    if next[axis] >= grid.dims[axis] {
        return;
    }
    let inside = values[grid.index(at)] < 0.0;
    if inside == (values[grid.index(next)] < 0.0) {
        return;
    }
    let Some(ring) = ring(grid, cells, at, axis) else {
        return;
    };
    let [p, q, r, s] = if inside {
        ring
    } else {
        [ring[3], ring[2], ring[1], ring[0]]
    };
    out.extend([p, q, r, p, r, s]);
}

/// Returns the points of the four cells around the edge from corner `at` along `axis`, counter-
/// clockwise seen from the far end of the edge, or nothing when one is missing.
fn ring(grid: &Grid, cells: &[u32], at: [usize; 3], axis: usize) -> Option<[u32; 4]> {
    let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
    if at[b] == 0 || at[c] == 0 {
        return None;
    }
    let cell = |db: usize, dc: usize| {
        let mut q = at;
        q[b] -= db;
        q[c] -= dc;
        cells[grid.index(q)]
    };
    let ring = [cell(1, 1), cell(0, 1), cell(0, 0), cell(1, 0)];
    (!ring.contains(&NONE)).then_some(ring)
}
