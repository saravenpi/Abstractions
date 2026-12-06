//! Tests of the zones around a body: under it on the ground, on its back with the soles over its
//! hips, and in front, on a flank or behind outside its footprint.

use bevy::math::Vec2;

use super::super::rig::drawn;
use super::super::span::Drawn;
use super::brain::zone::{Zone, zone};

/// The zones are read off the drawn body: under it on the ground, on its back once the soles stand
/// over the hips, and in front,
/// on a flank or behind outside its footprint.
#[test]
fn the_zone_is_read_off_the_body() {
    let (body, rest) = drawn("boss");
    let drawn = Drawn {
        body: &body,
        rest: &rest,
    };
    let facing = Vec2::new(0.0, -1.0);
    let at = |x: f32, z: f32, rise: f32| zone(&drawn, (Vec2::new(x, z), facing), rise);
    assert_eq!(at(0.0, -0.5, 0.0), Zone::Under);
    assert_eq!(at(0.0, 0.5, body.height - 0.1), Zone::Under);
    assert_eq!(at(0.0, 0.0, body.height + 0.1), Zone::Back);
    assert_eq!(at(0.0, -10.0, 0.9), Zone::Front);
    assert_eq!(at(0.0, 10.0, 0.9), Zone::Behind);
    assert_eq!(at(10.0, 0.0, 0.9), Zone::Side);
}
