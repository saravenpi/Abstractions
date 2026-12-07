//! Tests for player ground detection, slope projection, and snap rules.

use bevy::prelude::*;

use super::ground::{Ground, slope_velocity, snap_velocity, walkable};

/// Slope projection keeps speed, climbs uphill and descends downhill.
#[test]
fn slope_projection_keeps_speed() {
    let normal = Vec3::new(-0.5, 0.866, 0.0).normalize();
    let uphill = slope_velocity(Vec3::new(5.0, 0.0, 0.0), normal);
    assert!((uphill.length() - 5.0).abs() < 1e-4);
    assert!(uphill.dot(normal).abs() < 1e-4);
    let downhill = slope_velocity(Vec3::new(-5.0, 0.0, 0.0), normal);
    assert!(uphill.y > 0.0 && downhill.y < 0.0);
    assert_eq!(slope_velocity(Vec3::ZERO, normal), Vec3::ZERO);
}

/// Steep ground and rising bodies are never grounded, and tiny gaps need no snap.
#[test]
fn walkable_and_snap_rules() {
    let flat = Ground {
        normal: Vec3::Y,
        gap: 0.01,
        under: None,
    };
    let steep = Ground {
        normal: Vec3::new(0.8, 0.6, 0.0),
        gap: 0.0,
        under: None,
    };
    assert!(walkable(Some(flat), false, false).is_some());
    assert!(walkable(Some(flat), true, true).is_none());
    assert!(walkable(Some(steep), false, false).is_none());
    let edge = Ground {
        normal: Vec3::new(0.79, 0.61, 0.0).normalize(),
        ..flat
    };
    assert!(walkable(Some(edge), false, false).is_none());
    assert!(walkable(Some(edge), false, true).is_some());
    assert_eq!(snap_velocity(flat.gap, 0.016), 0.0);
    assert!(snap_velocity(0.3, 0.016) < -10.0);
}
