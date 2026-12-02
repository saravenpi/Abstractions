//! Tests of the halo: its width follows the distance and the rows, and a grown box sticks out by
//! that width on every side, whatever its size and its scale.

use bevy::prelude::*;

use super::{grown, material, width};

/// A pixel at 540 rows and 60 degrees covers about 2.1 mm at one metre; twice as far it covers
/// twice as much, and on twice the rows half as much.
#[test]
fn the_halo_keeps_its_width_in_pixels() {
    let fov = 60f32.to_radians();
    let near = width(1.0, 1.0, fov, 540.0);
    assert!((near - 2.138e-3).abs() < 1e-5, "{near}");
    assert!((width(1.0, 2.0, fov, 540.0) - 2.0 * near).abs() < 1e-7);
    assert!((width(1.0, 1.0, fov, 1080.0) - 0.5 * near).abs() < 1e-7);
    assert!((width(2.0, 1.0, fov, 540.0) - 2.0 * near).abs() < 1e-7);
}

/// A long, flat bench and a cube, at their own size and scaled, grow by the same width on every
/// side: the hull is never thicker along the long side of a thing.
#[test]
fn a_grown_box_sticks_out_by_the_width_on_every_side() {
    let things = [
        (Vec3::new(1.5, 0.5, 0.4), Vec3::ONE),
        (Vec3::splat(0.25), Vec3::ONE),
        (Vec3::splat(0.5), Vec3::new(2.0, 0.5, 1.0)),
    ];
    for (half, scale) in things {
        let side = half * scale;
        let out = side * grown(half, scale, 0.004) - side;
        assert!(
            (out - Vec3::splat(0.004)).abs().max_element() < 1e-6,
            "{out}"
        );
    }
    let flat = grown(Vec3::new(1.0, 0.0, 1.0), Vec3::ONE, 0.004);
    assert!(flat.is_finite() && flat.y > 1.0);
}

/// The hull is drawn inside out, unlit, see-through and without fog, so only its rim shows.
#[test]
fn the_hull_shows_only_its_rim() {
    let paint = material(0.5);
    assert_eq!(
        paint.cull_mode,
        Some(bevy::render::render_resource::Face::Front)
    );
    assert!(paint.unlit && !paint.fog_enabled);
    assert_eq!(paint.alpha_mode, AlphaMode::Blend);
    assert_eq!(paint.base_color.alpha(), 0.5);
}
