//! Tests of where an arc points: a blow from ahead, behind, the left or the right of the camera
//! points at the top, the bottom, the left or the right edge, whatever way the camera turns, and
//! the normal stands in for an unknown attacker.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use super::aim::{bearing, edge, source};
use super::rig::near;

/// Width over height of the screen of the tests.
const WIDE: f32 = 16.0 / 9.0;

/// Returns the point of the edge a blow from `way` points at for a camera looking along `forward`
/// with the robot upright.
fn pointed(way: Vec3, forward: Vec3) -> Vec2 {
    edge(bearing(way, (forward, Vec3::Y), Vec3::Y), WIDE)
}

/// Ahead points at the top, behind at the bottom, the right at the right edge and the left at
/// the left edge, for a camera looking down the world axis.
#[test]
fn blows_point_at_the_edge_they_came_from() {
    let ahead = Vec3::NEG_Z;
    for (way, want) in [
        (Vec3::NEG_Z, Vec2::new(0.0, -0.5)),
        (Vec3::Z, Vec2::new(0.0, 0.5)),
        (Vec3::X, Vec2::new(0.5, 0.0)),
        (Vec3::NEG_X, Vec2::new(-0.5, 0.0)),
    ] {
        let got = pointed(way * 5.0, ahead);
        near(got.x, want.x);
        near(got.y, want.y);
    }
    near(bearing(Vec3::X, (ahead, Vec3::Y), Vec3::Y), FRAC_PI_2);
    near(bearing(Vec3::Z, (ahead, Vec3::Y), Vec3::Y).abs(), PI);
}

/// The bearing counts from the camera, not the world: turned to look along +X, a blow from +X is
/// ahead, one from +Z on the right and one from -Z on the left. A camera pitched down still sees
/// a blow from ahead at the top.
#[test]
fn the_bearing_follows_the_yaw_of_the_camera() {
    let turned = Vec3::X;
    near(pointed(Vec3::X, turned).y, -0.5);
    near(pointed(Vec3::Z, turned).x, 0.5);
    near(pointed(Vec3::NEG_Z, turned).x, -0.5);
    let pitched = Vec3::new(0.0, -0.7, -0.7).normalize();
    near(pointed(Vec3::NEG_Z, pitched).y, -0.5);
    let down = (Vec3::NEG_Y, Vec3::NEG_Z);
    near(bearing(Vec3::NEG_Z, down, Vec3::Y), 0.0);
}

/// A blow at a diagonal lies on the screen at the same angle, so it meets the edge where the
/// diagonal of the screen does not.
#[test]
fn a_diagonal_blow_keeps_its_angle_on_a_wide_screen() {
    let got = edge(std::f32::consts::FRAC_PI_4, WIDE);
    near(got.y, -0.5);
    near(got.x * WIDE, 0.5);
}

/// The attacker's place sets the way when it is known and apart from the contact; else the
/// normal of the blow does.
#[test]
fn the_normal_stands_in_for_an_unknown_attacker() {
    let (at, normal) = (Vec3::new(1.0, 1.0, 0.0), Vec3::X);
    assert_eq!(source(at, normal, None), normal);
    assert_eq!(source(at, normal, Some(at)), normal);
    assert_eq!(
        source(at, normal, Some(Vec3::new(1.0, 1.0, -4.0))),
        Vec3::NEG_Z * 4.0
    );
}
