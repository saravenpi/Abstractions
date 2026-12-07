//! Tests that the wet shore stays at the shore: the terrain darkens and paints the sea only from the height
//! of each pixel over sea level, so dry ground over the swash is never wet, at any distance and on any node.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::blend::smooth;
use super::tune::{EDGE, WET_FLOOR, WET_HEIGHT};
use crate::render::PlaceUniform;

/// The shader of the sea from any distance.
const OFFING: &str = include_str!("offing.wesl");

/// The shader of the ground, which hands the terrain to `coast`.
const GROUND: &str = include_str!("../ground.wesl");

/// Returns how wet ground `altitude` metres above sea level is, as `offing_wet` of `offing.wesl`.
fn wet(altitude: f32) -> f32 {
    (1.0 - smooth(0.0, WET_HEIGHT, altitude)) * smooth(-WET_FLOOR - 0.5, -WET_FLOOR, altitude)
}

/// Returns how much of the painted sea covers ground `altitude` metres above sea level whose height changes
/// by `width` metres across a pixel, past the hand-over, as `coast` of `offing.wesl`.
fn cover(altitude: f32, width: f32) -> f32 {
    smooth(0.0, width.max(EDGE), (-altitude).max(0.0))
}

/// Above the swash no ground is wet and no sea is painted, whatever the height changes across a pixel: a
/// millimetre near, a kilometre on a coarse node seen from orbit.
#[test]
fn dry_ground_is_never_wet() {
    let heights = (0..=2000).map(|step| WET_HEIGHT + step as f32 * step as f32 * 0.01);
    for altitude in heights {
        assert_eq!(wet(altitude), 0.0, "{altitude} m");
        for width in [1.0e-3, 0.1, 10.0, 1.0e3, 1.0e5] {
            assert_eq!(
                cover(altitude, width),
                0.0,
                "{altitude} m, {width} m a pixel"
            );
        }
    }
    assert!(OFFING.contains("let shore = 1.0 - smoothstep(0.0, OFFING_WET_HEIGHT, altitude);"));
    assert!(OFFING.contains("let bed = lit * mix(1.0, OFFING_WET_DARK, offing_wet(altitude.x));"));
    assert!(OFFING.contains("let depth = max(-altitude.x, 0.0);"));
    assert!(OFFING.contains("let cover = far * offing_edge(depth, altitude.y);"));
    assert_eq!(OFFING.matches("altitude.y").count(), 1);
    assert!(GROUND.contains("let height = altitude_at(place, in.world_position.xyz);"));
    assert!(GROUND.contains("let altitude = vec2<f32>(height, fwidth(height));"));
}

/// From a cockpit three kilometres over a planet of forty, ground two centimetres over the swash reads dry
/// at every distance out to the horizon: the 32-bit height the shader measures does not sink it.
#[test]
fn far_ground_reads_dry_from_altitude() {
    let (radius, high) = (40_000.0_f64, 3_000.0_f64);
    let up = DVec3::new(0.2, 0.9, -0.4).normalize();
    let eye = Vec3::new(12.5, -3.25, 40.0);
    let centre = eye.as_dvec3() - up * (radius + high);
    let place = PlaceUniform {
        centre: centre.as_vec3().extend(radius as f32),
        ..default()
    }
    .seen_from(eye, up.as_vec3(), high);
    let side = up.any_orthonormal_vector();
    let horizon = (radius / (radius + high)).acos();
    for step in 0..=400 {
        let tilt = horizon * f64::from(step) / 400.0;
        for turn in 0..8 {
            let across = DQuat::from_axis_angle(up, f64::from(turn) * 0.785) * side;
            let dir = up * tilt.cos() + across * tilt.sin();
            let ground = centre + dir * (radius + f64::from(WET_HEIGHT) + 0.02);
            let altitude = place.altitude_at(ground.as_vec3());
            assert_eq!(wet(altitude), 0.0, "{altitude} m at {tilt} rad");
        }
    }
}
