//! Tests of the ground under a walker: its root stays on the ground up a hill, and off a ledge it
//! falls under gravity rather than being carried down.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::Detail;
use super::fixtures::quadruped_with;
use super::tests_hill::{DT, ramp, track};

/// A walker up a 20 degree hill keeps its root on the ground under it at every step, so what
/// reads where it stands (its collisions, its bite) reads it there.
#[test]
fn the_root_follows_the_ground_up_a_hill() {
    let body = quadruped_with(1, 0.4);
    let ground = |p: Vec2| ramp(p, 20.0_f32.to_radians());
    let goal = Vec3::new(25.0, 0.0, 0.0);
    track(&body, (goal, Detail::Full), &ground, |m| {
        let off = m.root.at.y - ground(m.root.at.xz());
        assert!(
            off.abs() < 1e-3,
            "root {off} m off the ground at {}",
            m.root.at
        );
    });
}

/// A walker led off a ledge 3 m high falls under gravity: its body never drops more than a fall
/// would take it in one step, and it ends on the ground below.
#[test]
fn a_walker_off_a_ledge_falls() {
    let body = quadruped_with(1, 0.4);
    let ground = |p: Vec2| if p.x < 5.0 { 3.0 } else { 0.0 };
    let goal = Vec3::new(20.0, 0.0, 0.0);
    let (mut last, mut speed) = (None::<f32>, 0.0_f32);
    track(&body, (goal, Detail::Full), &ground, |m| {
        let y = m.root.place.y;
        let drop = last.map_or(0.0, |was| was - y);
        speed = if drop > 0.05 { speed + 22.0 * DT } else { 0.0 };
        assert!(
            drop <= (speed + 22.0 * DT) * DT + 0.05,
            "dropped {drop} m in one step to {y}"
        );
        last = Some(y);
    });
    assert!(
        last.is_some_and(|y| y < 0.5 * body.height),
        "ended at {last:?}"
    );
}
