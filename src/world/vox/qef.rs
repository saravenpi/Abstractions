//! Placing the vertex of a cell: the point closest to the planes of its crossings, pulled a little
//! toward their mean, and kept inside the cell. Planes that meet at an edge or a corner put the vertex
//! on it, which is what keeps the floors flat and the walls straight.

use bevy::prelude::*;

use super::tune::BIAS;

/// Returns the vertex of a cell, in its own coordinates from 0 to 1, from the crossings of its edges at
/// `points` with the surface normals `normals` there.
pub fn place(points: &[Vec3], normals: &[Vec3]) -> Vec3 {
    let count = points.len().max(1) as f32;
    let mass = points.iter().copied().sum::<Vec3>() / count;
    let mut a = Mat3::from_diagonal(Vec3::splat(BIAS));
    let mut b = Vec3::ZERO;
    for (p, n) in points.iter().zip(normals) {
        a += Mat3::from_cols(*n * n.x, *n * n.y, *n * n.z);
        b += *n * n.dot(*p - mass);
    }
    let shift = a.inverse() * b;
    (mass + shift).clamp(Vec3::ZERO, Vec3::ONE)
}
