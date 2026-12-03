//! Pictures of the heads of the long two-handed tools, the greatsword, the glaive and the maul, and
//! of the pickaxe, drawn on the same diagonal as every other tool so they read apart from the sword,
//! the spear and the hammer at the smallest size.

use super::raster::Spot;

/// Share of the tool length the blade of a greatsword takes, from the tip to the guard.
pub(super) const GREAT: f32 = 0.6;

/// Returns whether `at` is on a greatsword `length` long: a broad blade with a narrow ricasso
/// above a wide guard, and a pommel at the butt.
pub(super) fn great(at: Spot, length: f32) -> bool {
    let (t, v) = (at.back, at.side);
    let long = GREAT * length;
    let taper = (t / (0.2 * long).max(0.05)).min(1.0);
    let wide = if t > 0.85 * long { 0.065 } else { 0.11 * taper };
    let blade = (0.0..=long).contains(&t) && v.abs() <= wide;
    let guard = (long..=long + 0.05).contains(&t) && v.abs() <= 0.22;
    let pommel = (length - 0.06..=length).contains(&t) && v.abs() <= 0.06;
    blade || guard || pommel
}

/// Returns whether `at` is on a glaive head over a shaft `half` wide: a single edge bellying out
/// to one side of the shaft and a short hook on the other.
pub(super) fn glaive(at: Spot, half: f32) -> bool {
    let (t, v) = (at.back, at.side);
    let rise = (t / 0.12).min(1.0) * ((0.36 - t) / 0.1).min(1.0);
    let edge = (0.0..=0.36).contains(&t) && v >= -half && v <= half + 0.13 * rise;
    let hook = (0.24..=0.3).contains(&t) && (-half - 0.08..=-half).contains(&v);
    edge || hook
}

/// Returns whether `at` is on a maul head: a wide block square across the shaft, its two faces
/// stepped in at the ends.
pub(super) fn maul(at: Spot) -> bool {
    let (t, v) = (at.back, at.side);
    let core = (0.0..=0.24).contains(&t) && v.abs() <= 0.16;
    let faces = (0.03..=0.21).contains(&t) && v.abs() <= 0.25;
    core || faces
}

/// Returns whether `at` is on a pickaxe head: a bar across the shaft that sweeps back and narrows to
/// a point at each end, over a socket on the shaft.
pub(super) fn pick(at: Spot) -> bool {
    let (t, v) = (at.back, at.side);
    let reach = (v.abs() / 0.31).min(1.0);
    let bow = 0.1 + 0.08 * reach * reach;
    let bar = (t - bow).abs() <= 0.055 * (1.0 - reach);
    let eye = (0.05..=0.19).contains(&t) && v.abs() <= 0.06;
    bar || eye
}
