//! The relief of each bark: a height from 0 to 1 over one band of the atlas, the same at both ends of its
//! repeat along the trunk and on both sides of the seam round it, so the bark tiles.

use super::atlas::Bark;
use crate::universe::hash::child;

/// Furrows round a trunk.
const FURROWS: f32 = 12.0;

/// Plates along one repeat and round a trunk.
const PLATES: (i32, i32) = (24, 6);

/// Cells along one repeat and round a trunk that each hold one mark of smooth bark.
const MARKS: (i32, i32) = (48, 3);

/// Ledges along one repeat of ringed bark.
const RINGS: f32 = 48.0;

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

/// Returns the height of furrowed bark: ridges that wander up the trunk, broken along their length.
fn furrowed(u: f32, round: f32) -> f32 {
    let wander = cloud(0xB0, (u * 32.0, round * 6.0), (32, 6)) - 0.5;
    let phase = round * FURROWS + wander * 1.6;
    let ridge = 1.0 - (2.0 * (phase - phase.floor()) - 1.0).abs();
    let breaks = cloud(0xB1, (u * 96.0, round * 12.0), (96, 12));
    ridge.powf(0.6) * (0.7 + 0.3 * breaks)
}

/// Returns the height of plated bark: flat plates, longer than wide, with a crack between each two.
fn plated(u: f32, round: f32) -> f32 {
    let (x, y) = (u * PLATES.0 as f32, round * PLATES.1 as f32);
    let (mut near, mut next) = (f32::MAX, f32::MAX);
    for row in (y.floor() as i32 - 1)..=(y.floor() as i32 + 1) {
        for column in (x.floor() as i32 - 1)..=(x.floor() as i32 + 1) {
            let px = column as f32 + knot(0xB2, (column, row), PLATES);
            let py = row as f32 + knot(0xB3, (column, row), PLATES);
            let far = (x - px).hypot(y - py);
            next = next.min(far.max(near));
            near = near.min(far);
        }
    }
    let grain = cloud(0xB4, (u * 128.0, round * 16.0), (128, 16));
    ((next - near) * 3.0).clamp(0.0, 1.0).sqrt() * (0.8 + 0.2 * grain)
}

/// Returns the height of smooth bark: an even skin with short sunken marks that lie round the trunk.
fn smooth(u: f32, round: f32) -> f32 {
    let (x, y) = (u * MARKS.0 as f32, round * MARKS.1 as f32);
    let cell = (x.floor() as i32, y.floor() as i32);
    let dx = x - x.floor() - (0.3 + 0.4 * knot(0xB5, cell, MARKS));
    let dy = y - y.floor() - 0.5;
    let long = 0.15 + 0.3 * knot(0xB6, cell, MARKS);
    let mark = (1.0 - (dx / 0.07).powi(2) - (dy / long).powi(2)).max(0.0);
    let grain = cloud(0xB7, (u * 64.0, round * 8.0), (64, 8));
    0.62 + 0.1 * grain - 0.5 * mark
}

/// Returns the height of ringed bark: ledges round the trunk that rise and drop, over fibres.
fn ringed(u: f32, round: f32) -> f32 {
    let drift = 0.3 * cloud(0xB8, (u * 16.0, round * 4.0), (16, 4));
    let step = u * RINGS + drift;
    let ledge = (step - step.floor()).powf(0.7);
    let fibre = cloud(0xB9, (u * 16.0, round * 48.0), (16, 48));
    0.2 + 0.6 * ledge + 0.2 * fibre
}

/// Returns the height from 0 to 1 of the relief of `bark` at the share `u` of its repeat along the trunk and
/// the share `round` of the way round it.
pub fn bark(bark: Bark, u: f32, round: f32) -> f32 {
    let height = match bark {
        Bark::Furrowed => furrowed(u, round),
        Bark::Plated => plated(u, round),
        Bark::Smooth => smooth(u, round),
        Bark::Ringed => ringed(u, round),
    };
    height.clamp(0.0, 1.0)
}
