//! The visor: a contoured obsidian glass shield swept beneath the V-brow and above the
//! mandible guard. Its normals are smooth so the sky and star glide across it, and its rim sinks
//! into the helmet cavity all round.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::head::surface;
use super::loose;

/// Number of columns of corners across the visor, from its left edge to its right.
const ACROSS: usize = 29;

/// Number of vertical rows across the visor, from chin guard to V-brow.
const ROWS: usize = 9;

/// How far the visor wraps round each side from straight ahead, in radians.
const WRAP: f32 = 1.18;

/// How far the visor stands proud of the recessed eye cavity at its rim and its peak, in meters.
const PROUD: (f32, f32) = (0.005, 0.018);

/// How deep the rim of the visor sinks into the helmet cavity all round, in meters.
const SINK: f32 = 0.016;

/// Number of triangles of the visor: two a cell of its face and two a step round its rim.
#[cfg(test)]
pub const VISOR_TRIANGLES: usize = 2 * (ACROSS - 1) * (ROWS - 1) + 4 * (ACROSS + ROWS - 2);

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

/// Returns the contoured `(y_bot, y_top)` bounds at signed horizontal parameter `u`.
fn span(u: f32) -> (f32, f32) {
    let au = u.abs();
    let bot = 0.125 + 0.042 * au * (2.0 - au);
    let top = 0.268 + 0.022 * (au * PI).sin() - 0.022 * au * au;
    (bot, top)
}

/// Returns the visor corner at column `i` and row `j`, either on the face or sunk at the rim.
fn point(i: usize, j: usize, sunk: bool) -> Vec3 {
    let u = i as f32 / (ACROSS - 1) as f32 * 2.0 - 1.0;
    let v = j as f32 / (ROWS - 1) as f32;
    let (bot, top) = span(u);
    let y = bot + (top - bot) * v;
    let angle = 1.5 * PI + u * WRAP;
    let bulge = (u * FRAC_PI_2).cos() * ((v * 2.0 - 1.0) * FRAC_PI_2).cos();
    let offset = if sunk {
        -SINK
    } else {
        PROUD.0 + (PROUD.1 - PROUD.0) * bulge
    };
    surface(y, angle, offset)
}

/// Returns the smooth outward normal of the face of the visor at column `i` and row `j`.
fn normal(i: usize, j: usize) -> Vec3 {
    let at = |i: usize, j: usize| point(i, j, false);
    let (left, right) = (i.saturating_sub(1), (i + 1).min(ACROSS - 1));
    let (down, up) = (j.saturating_sub(1), (j + 1).min(ROWS - 1));
    let n = (at(right, j) - at(left, j))
        .cross(at(i, up) - at(i, down))
        .normalize_or_zero();
    let here = at(i, j);
    let out = Vec3::new(here.x, 0.0, here.z);
    if n.dot(out) < 0.0 { -n } else { n }
}

/// Lays the face of the visor: two triangles a cell, each corner with its smooth normal.
fn face(sheet: &mut Sheet) {
    let at = |i: usize, j: usize| (point(i, j, false), normal(i, j));
    let cells = (0..ACROSS - 1).flat_map(|i| (0..ROWS - 1).map(move |j| (i, j)));
    for (i, j) in cells {
        let [a, b, c, d] = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
        sheet.tri([a.0, b.0, c.0], [a.1, b.1, c.1]);
        sheet.tri([a.0, c.0, d.0], [a.1, c.1, d.1]);
    }
}

/// Returns the corners round the edge of the visor in order: along its lower edge, up its right
/// side, back along its brow and down its left side.
fn border() -> Vec<(usize, usize)> {
    let (last, top) = (ACROSS - 1, ROWS - 1);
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
    let middle = point(ACROSS / 2, ROWS / 2, false);
    for (k, &(i, j)) in ring.iter().enumerate() {
        let (n, m) = ring[(k + 1) % ring.len()];
        let edge = [point(i, j, false), point(n, m, false)];
        let under = [point(n, m, true), point(i, j, true)];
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
