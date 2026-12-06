//! The visor: one dark shield of glass over the whole front of the helmet. It stands a little
//! proud of the shell and most in its middle, its normals are smooth so the sky and the star slide
//! over it, and its rim sinks under the shell all round, so it reads as set into the helmet.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::head::{ROUND, girth};
use super::loose;

/// Number of columns of corners across the visor, from its left edge to its right.
const ACROSS: usize = 15;

/// Heights of the rows of corners above the neck joint, in meters, from the lower edge to the
/// brow. The middle row is the widest ring of the shell.
const ROWS: [f32; 5] = [0.1, 0.145, 0.19, 0.23, 0.27];

/// How far the visor wraps round each side from straight ahead, in radians: 63 degrees.
const WRAP: f32 = 1.1;

/// How far the visor stands proud of the curve of the shell at its rim and in its middle, in meters.
const PROUD: (f32, f32) = (0.006, 0.018);

/// How deep the rim of the visor sinks under the curve of the shell, in meters: deeper than the
/// flat facets of the shell lie under that curve.
const SINK: f32 = 0.012;

/// Number of triangles of the visor: two a cell of its face and two a step round its rim.
#[cfg(test)]
pub const VISOR_TRIANGLES: usize =
    2 * (ACROSS - 1) * (ROWS.len() - 1) + 4 * (ACROSS + ROWS.len() - 2);

/// The triangles of the visor as they are laid: three corners each.
#[derive(Default)]
struct Sheet {
    /// Corner positions.
    positions: Vec<[f32; 3]>,
    /// Corner normals.
    normals: Vec<[f32; 3]>,
}

impl Sheet {
    /// Adds the triangle `corners` with the corner normals `normals`, wound to face where they point.
    fn tri(&mut self, corners: [Vec3; 3], normals: [Vec3; 3]) {
        let facing = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
        let flip = facing.dot(normals[0] + normals[1] + normals[2]) < 0.0;
        let order = if flip { [0, 2, 1] } else { [0, 1, 2] };
        for k in order {
            self.positions.push(corners[k].to_array());
            self.normals.push(normals[k].to_array());
        }
    }
}

/// Returns how far the corner at column `i` and row `j` stands off the curve of the shell, in
/// meters: [`PROUD`] at the rim, rising smoothly to its most in the middle.
fn proud(i: usize, j: usize) -> f32 {
    let u = i as f32 / (ACROSS - 1) as f32 * 2.0 - 1.0;
    let (low, high) = (ROWS[0], ROWS[ROWS.len() - 1]);
    let v = (ROWS[j] - low) / (high - low) * 2.0 - 1.0;
    let bulge = (u * FRAC_PI_2).cos() * (v * FRAC_PI_2).cos();
    PROUD.0 + (PROUD.1 - PROUD.0) * bulge
}

/// Returns the corner at column `i` and row `j`, `lift` meters off the curve of the shell drawn
/// through the same angle: outside it when positive, under it when negative.
fn point(i: usize, j: usize, lift: f32) -> Vec3 {
    let u = i as f32 / (ACROSS - 1) as f32 * 2.0 - 1.0;
    let angle = 1.5 * PI + u * WRAP;
    let half = girth(ROWS[j]) + Vec2::splat(lift);
    let curve = |t: f32| t.signum() * t.abs().powf(2.0 / ROUND);
    Vec3::new(
        curve(angle.cos()) * half.x,
        ROWS[j],
        curve(angle.sin()) * half.y,
    )
}

/// Returns the smooth outward normal of the face of the visor at column `i` and row `j`.
fn normal(i: usize, j: usize) -> Vec3 {
    let at = |i: usize, j: usize| point(i, j, proud(i, j));
    let (left, right) = (i.saturating_sub(1), (i + 1).min(ACROSS - 1));
    let (down, up) = (j.saturating_sub(1), (j + 1).min(ROWS.len() - 1));
    let n = (at(right, j) - at(left, j))
        .cross(at(i, up) - at(i, down))
        .normalize_or_zero();
    let here = at(i, j);
    let out = Vec3::new(here.x, 0.0, here.z);
    if n.dot(out) < 0.0 { -n } else { n }
}

/// Lays the face of the visor: two triangles a cell, each corner with its smooth normal.
fn face(sheet: &mut Sheet) {
    let at = |i: usize, j: usize| (point(i, j, proud(i, j)), normal(i, j));
    let cells = (0..ACROSS - 1).flat_map(|i| (0..ROWS.len() - 1).map(move |j| (i, j)));
    for (i, j) in cells {
        let [a, b, c, d] = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
        sheet.tri([a.0, b.0, c.0], [a.1, b.1, c.1]);
        sheet.tri([a.0, c.0, d.0], [a.1, c.1, d.1]);
    }
}

/// Returns the corners round the edge of the visor in order: along its lower edge, up its right
/// side, back along its brow and down its left side.
fn border() -> Vec<(usize, usize)> {
    let (last, top) = (ACROSS - 1, ROWS.len() - 1);
    let low = (0..last).map(|i| (i, 0));
    let right = (0..top).map(move |j| (last, j));
    let brow = (1..=last).rev().map(move |i| (i, top));
    let left = (1..=top).rev().map(|j| (0, j));
    low.chain(right).chain(brow).chain(left).collect()
}

/// Lays the rim of the visor: a flat band from its edge down under the shell, all round, facing
/// away from the middle of the visor.
fn rim(sheet: &mut Sheet) {
    let ring = border();
    let middle = point(ACROSS / 2, ROWS.len() / 2, 0.0);
    for (k, &(i, j)) in ring.iter().enumerate() {
        let (n, m) = ring[(k + 1) % ring.len()];
        let edge = [point(i, j, proud(i, j)), point(n, m, proud(n, m))];
        let under = [point(n, m, -SINK), point(i, j, -SINK)];
        let away = (edge[0] + edge[1]) * 0.5 - middle;
        let flat = (edge[1] - edge[0])
            .cross(under[0] - edge[0])
            .normalize_or_zero();
        let flat = if flat.dot(away) < 0.0 { -flat } else { flat };
        sheet.tri([edge[0], edge[1], under[0]], [flat; 3]);
        sheet.tri([edge[0], under[0], under[1]], [flat; 3]);
    }
}

/// Builds the visor in the frame of the head.
pub fn visor() -> Mesh {
    let mut sheet = Sheet::default();
    face(&mut sheet);
    rim(&mut sheet);
    let count = sheet.positions.len();
    loose(sheet.positions, sheet.normals, vec![[0.5, 0.5]; count])
}
