//! Tests of the fall of a body that died: it starts where the animal stood, takes about a second and
//! longer for a bigger body, drops first when it died off the ground, and no part of it goes under the
//! ground on the way.

use bevy::math::Vec3;

use super::super::fixtures::quadruped_with;
use super::super::pose::Placed;
use super::super::rig::Motion;
use super::hull::{Shape, lowest};
use super::tune::CLEAR;
use super::{Fall, lain};
use crate::life::body::Body;

/// Gravity of the test world in metres per second squared.
const G: f32 = 9.81;

/// Seconds between two looks at a falling body.
const FRAME: f32 = 1.0 / 30.0;

/// Returns `body` standing at the origin of its body frame with its whole pose raised `up` metres.
fn standing(body: &Body, up: f32) -> Vec<Placed> {
    let mut pose = Motion::new(body, Vec3::ZERO, Vec3::NEG_Z, 4).pose(body);
    pose.iter_mut().for_each(|p| p.0.y += up);
    pose
}

/// Returns the pose of `fall` `t` seconds after the death.
fn at(fall: &Fall, t: f32) -> Vec<Placed> {
    let mut pose = Vec::new();
    fall.pose(t, &mut pose);
    pose
}

/// The fall starts where the animal stood, lies still in about a second, and a body four times as
/// tall takes twice as long, as a pendulum would.
#[test]
fn a_body_falls_in_about_a_second() {
    let body = quadruped_with(1, 0.4);
    let start = standing(&body, 0.5);
    let fall = Fall::new(&body, 3, &start, G);
    let first = at(&fall, 0.0);
    for (a, b) in first.iter().zip(&start) {
        assert!(
            a.0.distance(b.0) < 1e-3,
            "a part starts at {} not {}",
            a.0,
            b.0
        );
    }
    assert!(
        !fall.done(0.8) && fall.done(1.5),
        "it does not lie still in about a second"
    );
    let mut tall = body.clone();
    tall.height *= 4.0;
    let slow = Fall::new(&tall, 3, &start, G);
    assert!(
        !slow.done(1.5) && slow.done(3.0),
        "a tall body falls as fast as a small one"
    );
}

/// No part of a falling body goes under the ground at any moment, for either side it falls on.
#[test]
fn no_part_goes_under_the_ground() {
    for necks in [1, 3] {
        let body = quadruped_with(necks, 0.35);
        for key in [5, 6] {
            let shape = Shape::stood(&body, key);
            let fall = Fall::new(&body, key, &standing(&body, 0.3), G);
            for frame in 0..90 {
                let pose = at(&fall, frame as f32 * FRAME);
                let low = pose
                    .iter()
                    .zip(&shape.own)
                    .map(|(&(at, rot, _), points)| lowest(points, (at, rot)))
                    .fold(f32::INFINITY, f32::min);
                assert!(
                    low > CLEAR - 1e-4,
                    "key {key}, frame {frame}: {low} m in the ground"
                );
            }
        }
    }
}

/// A body that died three metres over the ground drops as a stone does, unbent, and then lies as one
/// that died on the ground.
#[test]
fn a_body_off_the_ground_drops_first() {
    let body = quadruped_with(1, 0.4);
    let start = standing(&body, 3.0);
    let fall = Fall::new(&body, 11, &start, G);
    let t = 0.3;
    let dropped = at(&fall, t);
    for (a, b) in dropped.iter().zip(&start) {
        let fell = b.0.y - a.0.y;
        assert!(
            (fell - 0.5 * G * t * t).abs() < 1e-3,
            "a part fell {fell} m in {t} s"
        );
    }
    assert_eq!(at(&fall, 10.0), lain(&body, 11));
}
