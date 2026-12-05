//! The steady cascades: a field of view that breathes by a degree changes the size of the far
//! shadow texels at most once, where Bevy's own sizing changes it on nearly every step.

use bevy::light::CascadeShadowConfigBuilder;
use bevy::prelude::*;

use super::steady::{rounded, slices};

/// Returns the texel size of the last cascade at a vertical field of view of `fov` radians.
fn last_texel(fov: f32) -> f32 {
    let projection = Projection::Perspective(PerspectiveProjection {
        fov,
        aspect_ratio: 16.0 / 9.0,
        ..default()
    });
    let config = CascadeShadowConfigBuilder {
        num_cascades: 4,
        minimum_distance: 0.1,
        first_cascade_far_bound: 12.0,
        maximum_distance: 220.0,
        overlap_proportion: 0.2,
    }
    .build();
    let sun = Mat4::from_quat(Quat::from_rotation_x(-0.8));
    let built = slices(&projection, &config, sun, sun.transpose(), 2048.0);
    built.last().expect("four cascades").texel_size
}

/// Sizes round up and hold between steps; over a sweep of one degree in a hundred steps the far
/// texel changes size at most once.
#[test]
fn a_breathing_view_keeps_its_shadow_texels() {
    assert_eq!(rounded(100.0), rounded(101.0));
    assert!(rounded(100.0) >= 100.0 && rounded(100.0) <= 110.0);
    let sizes: Vec<f32> = (0..100)
        .map(|step| last_texel((75.0 + step as f32 * 0.01).to_radians()))
        .collect();
    let changes = sizes.windows(2).filter(|pair| pair[0] != pair[1]).count();
    assert!(changes <= 1, "{changes} changes of texel size: {sizes:?}");
}
