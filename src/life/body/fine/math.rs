//! Small arithmetic of the near shapes: easing, blending, darkening and lightening colours, and a smooth
//! seeded noise.

use bevy::math::{IVec3, Vec3};

use super::tune::PALE_GAIN;
use crate::universe::hash::cell;

/// Returns `t` clamped to 0 to 1 and eased in and out.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Returns the number `t` of the way from `a` to `b`.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Returns the colour `t` of the way from `a` to `b`.
pub fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
    ]
}

/// Returns `colour` made `k` times as bright, kept inside the colour range.
pub fn shade(colour: [f32; 3], k: f32) -> [f32; 3] {
    colour.map(|c| (c * k).clamp(0.0, 1.0))
}

/// Returns `colour` darkened to `k` times its brightness when `k` is under 1, and moved the share
/// `k - 1` of the way to white when it is over, so a pale colour still lightens. A dark colour gains
/// at most [`PALE_GAIN`] times its own luminance for a whole share, so its pale side is a paler
/// brown and not a white patch.
pub fn toward(colour: [f32; 3], k: f32) -> [f32; 3] {
    let light = luma(colour);
    let room = (PALE_GAIN * light / (1.0 - light).max(1e-4)).min(1.0);
    match k < 1.0 {
        true => shade(colour, k.max(0.0)),
        false => mix(colour, [1.0; 3], (k - 1.0).min(1.0) * room),
    }
}

/// Returns the relative luminance of a linear RGB colour.
pub fn luma(colour: [f32; 3]) -> f32 {
    0.2126 * colour[0] + 0.7152 * colour[1] + 0.0722 * colour[2]
}

/// Returns `colour` with its hue kept and its luminance moved to `target`: scaled down to darken,
/// mixed with white to lighten.
pub fn at_luma(colour: [f32; 3], target: f32) -> [f32; 3] {
    let (now, goal) = (luma(colour).max(1e-4), target.clamp(0.0, 1.0));
    match goal < now {
        true => shade(colour, goal / now),
        false => mix(colour, [1.0; 3], (goal - now) / (1.0 - now).max(1e-4)),
    }
}

/// Returns a smooth number from 0 to 1 at `p`, one new value per unit of space, the same for the same
/// `seed` and place.
pub fn noise(seed: u64, p: Vec3) -> f32 {
    let base = p.floor();
    let f = p - base;
    let w = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let at = base.as_ivec3();
    let knot = |x: i32, y: i32, z: i32| {
        (cell(seed, at + IVec3::new(x, y, z)) >> 40) as f32 / (1u64 << 24) as f32
    };
    let edge = |y: i32, z: i32| lerp(knot(0, y, z), knot(1, y, z), w.x);
    let face = |z: i32| lerp(edge(0, z), edge(1, z), w.y);
    lerp(face(0), face(1), w.z)
}
