//! Tests of the limbs of a dead body kept apart: as it lies and on the way down, no limb goes into the
//! torso or another limb, and a leg on the upper side rests on or over the leg under it.

use bevy::math::Vec3;

use super::super::fixtures::quadruped_with;
use super::super::pose::Placed;
use super::super::rig::Motion;
use super::hull::Shape;
use super::pill::overlap;
use super::rig::{KEYS, bodies, built};
use super::{Fall, lain};
use crate::life::body::Body;

/// Metres two capsules may go into each other and still count as resting on each other.
const TOUCH: f32 = 0.01;

/// Returns the deepest that two capsules of `shape` not joined by build go into each other in `pose`,
/// with the two parts.
fn deepest(shape: &Shape, pose: &[Placed]) -> (f32, usize, usize) {
    let mut worst = (0.0, 0, 0);
    let n = pose.len().min(64);
    for i in 0..n {
        for j in i + 1..n {
            let (Some(p), Some(q)) = (shape.pills[i], shape.pills[j]) else {
                continue;
            };
            let depth = overlap(&p.at((pose[i].0, pose[i].1)), &q.at((pose[j].0, pose[j].1)));
            if shape.joined[i] >> j & 1 == 0 && depth > worst.0 {
                worst = (depth, i, j);
            }
        }
    }
    worst
}

/// No body the generator makes, laid with any key, lies with a limb in the torso or in another limb.
#[test]
fn no_limb_lies_in_another() {
    for (name, body) in bodies() {
        for key in KEYS {
            let shape = Shape::stood(&body, key);
            let (depth, i, j) = deepest(&shape, &lain(&body, key));
            assert!(
                depth < TOUCH,
                "{name}, key {key}: parts {i} and {j} go {depth} m into each other"
            );
        }
    }
}

/// No hand-built body with limbs, falling with any key, has a limb in the torso or in another limb at
/// any moment of its fall.
#[test]
fn no_limb_goes_into_another_as_it_falls() {
    for (name, body) in built() {
        for key in KEYS {
            let shape = Shape::stood(&body, key);
            let start = Motion::new(&body, Vec3::ZERO, Vec3::NEG_Z, key).pose(&body);
            let fall = Fall::new(&body, key, &start, 9.81);
            let mut pose = Vec::new();
            for frame in 0..75 {
                fall.pose(frame as f32 / 30.0, &mut pose);
                let (depth, i, j) = deepest(&shape, &pose);
                assert!(
                    depth < TOUCH,
                    "{name}, key {key}, frame {frame}: parts {i} and {j} go {depth} m into each other"
                );
            }
        }
    }
}

/// Returns the height of the knee of the leg `leg` of `body` lying as `pose`: where its second bone
/// hangs from.
fn knee(body: &Body, pose: &[Placed], leg: usize) -> f32 {
    pose[usize::from(body.legs[leg].bones[1])].0.y
}

/// A quadruped lying on its side rests each leg of the upper side on or over the leg of the same rank
/// on the lower side, never under it.
#[test]
fn the_upper_legs_rest_on_the_lower_ones() {
    let body = quadruped_with(1, 0.4);
    for key in KEYS {
        let pose = lain(&body, key);
        for (a, b) in [(0, 1), (2, 3)] {
            let hip = |leg: usize| pose[usize::from(body.legs[leg].bones[0])].0.y;
            let (upper, lower) = if hip(a) > hip(b) { (a, b) } else { (b, a) };
            let (up, down) = (knee(&body, &pose, upper), knee(&body, &pose, lower));
            assert!(
                up > down - TOUCH,
                "key {key}: an upper knee at {up} m under the lower at {down} m"
            );
        }
    }
}
