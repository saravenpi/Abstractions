//! Computer tests: the arrow of the ship on the charts. The tests of the pointer and the
//! keys of the map are with the map screen, `crate::map::screen`.

use std::f32::consts::PI;
use std::f64::consts::FRAC_PI_2;

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::*;

/// Returns where an arrow turned clockwise by `angle` from up points on the screen, whose y
/// axis points down.
fn on_screen(angle: f32) -> Vec2 {
    Vec2::new(angle.sin(), -angle.cos())
}

/// A ship pointing along +X on the system plane draws an arrow pointing right, along -Z up,
/// along +Z down and along -X left. A pitched or rolled ship points where its nose heads, and
/// a nose straight up points the way the top faced.
#[test]
fn the_arrow_points_where_the_nose_points_on_the_chart() {
    let point = |nose: DVec3, top: DVec3| on_screen(bearing(nose, top));
    let cases = [
        (DVec3::X, Vec2::X),
        (DVec3::NEG_Z, Vec2::NEG_Y),
        (DVec3::Z, Vec2::Y),
        (DVec3::NEG_X, Vec2::NEG_X),
    ];
    for (nose, wanted) in cases {
        assert!(point(nose, DVec3::Y).distance(wanted) < 1e-5, "{nose}");
    }
    let pitched = DQuat::from_rotation_x(0.5);
    let nose = pitched * DVec3::NEG_Z;
    assert!(nose.y > 0.4 && point(nose, pitched * DVec3::Y).distance(Vec2::NEG_Y) < 1e-5);
    let east = DQuat::from_rotation_y(-FRAC_PI_2) * DQuat::from_rotation_z(0.7);
    assert!(point(east * DVec3::NEG_Z, east * DVec3::Y).distance(Vec2::X) < 1e-5);
    let up = DQuat::from_rotation_x(FRAC_PI_2);
    assert!(point(up * DVec3::NEG_Z, up * DVec3::Y).distance(Vec2::NEG_Y) < 1e-5);
    assert!((bearing(DVec3::Z, DVec3::Y).abs() - PI).abs() < 1e-5);
}
