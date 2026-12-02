//! The relief of each covering: a height from 0 to 1 over one repeat of the hide detail, the same at
//! both edges so the detail tiles. Fur is strands, scales overlap in rows, bare skin is creased in
//! cells, shell has growth ridges and horn has fibres.

use std::f32::consts::TAU;

use crate::life::body::fine::Cover;
use crate::universe::hash::child;

/// Scales across and rows of scales down one repeat. The rows are staggered, so their number is even.
const SCALES: (f32, f32) = (8.0, 10.0);

/// Cells of creased skin across and down one repeat.
const CELLS: i32 = 10;

/// Returns a number from 0 to 1 for the knot `at` of a lattice that repeats every `period` knots.
fn knot(salt: u64, at: (i32, i32), period: (i32, i32)) -> f32 {
    let x = at.0.rem_euclid(period.0) as u64;
    let y = at.1.rem_euclid(period.1) as u64;
    (child(salt, (x << 32) | y) >> 40) as f32 / (1u64 << 24) as f32
}

/// Returns a smooth number from 0 to 1 at `at`, in knots of a lattice that repeats every `period`.
fn cloud(salt: u64, at: (f32, f32), period: (i32, i32)) -> f32 {
    let (x, y) = (at.0.floor(), at.1.floor());
    let ease = |f: f32| f * f * (3.0 - 2.0 * f);
    let (wx, wy) = (ease(at.0 - x), ease(at.1 - y));
    let value = |dx: i32, dy: i32| knot(salt, (x as i32 + dx, y as i32 + dy), period);
    let low = value(0, 0) + (value(1, 0) - value(0, 0)) * wx;
    let high = value(0, 1) + (value(1, 1) - value(0, 1)) * wx;
    low + (high - low) * wy
}

/// Returns the height of overlapping scales at `u`, `v`: each row lies over the next, highest at its
/// free edge.
fn scales(u: f32, v: f32) -> f32 {
    let (x, y) = (u * SCALES.0, v * SCALES.1);
    let mut best = 0.0_f32;
    for row in (y.floor() as i32 - 1)..=(y.floor() as i32 + 1) {
        let shift = 0.5 * row.rem_euclid(2) as f32;
        let column = (x - shift).floor();
        for step in -1..=1 {
            let dx = x - (column + step as f32 + 0.5 + shift);
            let dy = y - (row as f32 + 0.5);
            let edge = (dx / 0.6).powi(2) + ((dy - 0.3) / 0.9).powi(2);
            let lift = 0.55 + 0.45 * ((dy + 0.6) / 1.5).clamp(0.0, 1.0);
            best = best.max(lift * (1.0 - edge).max(0.0).powf(0.35));
        }
    }
    best
}

/// Returns the height of creased skin at `u`, `v`: flat cells with a fold between each two.
fn creases(u: f32, v: f32) -> f32 {
    let (x, y) = (u * CELLS as f32, v * CELLS as f32);
    let (mut near, mut next) = (f32::MAX, f32::MAX);
    for row in (y.floor() as i32 - 1)..=(y.floor() as i32 + 1) {
        for column in (x.floor() as i32 - 1)..=(x.floor() as i32 + 1) {
            let px = column as f32 + knot(0x5C1, (column, row), (CELLS, CELLS));
            let py = row as f32 + knot(0x5C2, (column, row), (CELLS, CELLS));
            let far = (x - px).hypot(y - py);
            next = next.min(far.max(near));
            near = near.min(far);
        }
    }
    ((next - near) * 2.2).clamp(0.0, 1.0)
}

/// Returns the height from 0 to 1 of the relief of `cover` at `u`, `v`, each from 0 to 1 across one
/// repeat.
pub fn height(cover: Cover, u: f32, v: f32) -> f32 {
    let height = match cover {
        Cover::Fur => {
            let strands = cloud(0xF0, (u * 128.0, v * 8.0), (128, 8));
            0.7 * strands + 0.3 * cloud(0xF1, (u * 64.0, v * 16.0), (64, 16))
        }
        Cover::Scales => scales(u, v),
        Cover::Skin => creases(u, v),
        Cover::Shell => {
            let drift = 0.5 * cloud(0x5E, (u * 8.0, v * 8.0), (8, 8));
            let grain = cloud(0x5F, (u * 48.0, v * 48.0), (48, 48));
            0.5 + 0.3 * (TAU * (6.0 * v + drift)).sin() + 0.15 * grain
        }
        Cover::Horn => {
            let fibres = cloud(0x40, (u * 96.0, v * 4.0), (96, 4));
            0.35 + 0.4 * fibres + 0.12 * (TAU * 10.0 * v).sin()
        }
        Cover::Slick | Cover::Eye => 0.5 + 0.08 * cloud(0x51, (u * 6.0, v * 6.0), (6, 6)),
    };
    height.clamp(0.0, 1.0)
}
