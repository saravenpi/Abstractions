//! Small arithmetic of the near shapes: easing, blending colours and a smooth seeded noise.

use bevy::math::{IVec3, Vec3};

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
