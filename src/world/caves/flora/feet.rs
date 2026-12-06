//! The shapes of the feet of the growths of a cave: the corners a seat sets on the rock, the drawn mesh
//! is laid from and the colliders hull.

use std::f32::consts::TAU;

use bevy::prelude::*;

/// Returns the five corners of the foot of a crystal at `base` growing along the unit `axis`, `radius`
/// wide.
pub fn crystal_foot(base: Vec3, axis: Vec3, radius: f32) -> [Vec3; 5] {
    let right = axis.any_orthonormal_vector();
    let fwd = axis.cross(right);
    std::array::from_fn(|k| {
        let a = TAU * k as f32 / 5.0;
        base + (right * a.cos() + fwd * a.sin()) * radius
    })
}

/// Returns the six corners of a level hexagon around `centre`, `radius` metres from it.
pub fn hexagon(centre: Vec3, radius: f32) -> [Vec3; 6] {
    std::array::from_fn(|k| {
        let a = TAU * k as f32 / 6.0;
        centre + Vec3::new(a.cos(), 0.0, a.sin()) * radius
    })
}

/// Returns the six corners of the foot of the stem of a fungus at `base` under a cap `cap` metres wide.
pub fn fungus_foot(base: Vec3, cap: f32) -> [Vec3; 6] {
    hexagon(base, cap * 0.22)
}
