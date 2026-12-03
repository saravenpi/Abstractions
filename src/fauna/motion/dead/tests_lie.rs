//! Tests of how a dead body lies: every body the generator makes rests on the ground and none of it
//! is under it, the feet, the head and the tail lie on the ground or on a limb, the head lies lower
//! than the torso, the legs lie bent, and one carcass key always lies the same, however the animal
//! stood as it died.

use bevy::math::Vec3;

use super::super::pose::Placed;
use super::super::rig::Motion;
use super::hull::{Shape, locals, lowest};
use super::pill::overlap;
use super::rig::{KEYS, bodies, built, quadruped};
use super::tune::CLEAR;
use super::{Fall, lain};
use crate::life::body::{Body, PartKind};

/// Metres over the ground within which a part rests on it.
const ON: f32 = 0.06;

/// Metres apart within which two limbs rest on each other.
const REST: f32 = 0.01;

/// Returns the height of the lowest point of each part of `body` posed `pose` as the carcass `key` lies.
fn lows(body: &Body, pose: &[Placed], key: u64) -> Vec<f32> {
    let shape = Shape::stood(body, key);
    pose.iter()
        .zip(&shape.own)
        .map(|(&(at, rot, _), points)| lowest(points, (at, rot)))
        .collect()
}

/// Returns the limp parts of `shape` with no limp part hanging from them: the feet, the head and the
/// tip of the tail.
fn ends(shape: &Shape) -> Vec<usize> {
    let n = shape.limp.len();
    let hung = |i: usize| (i + 1..n).any(|c| shape.limp[c] && shape.parents[c] == Some(i));
    (1..n).filter(|&i| shape.limp[i] && !hung(i)).collect()
}

/// Returns whether part `i` of `shape` lying as `pose` rests on another limb it is not joined to: its
/// capsule within [`REST`] of that limb's. A foot of the upper side that lies across a leg of the lower
/// side rests on it, a limb thickness over the ground, as the module says: on the ground or on the
/// body.
fn propped(shape: &Shape, pose: &[Placed], i: usize) -> bool {
    let Some(mine) = shape.pills[i].map(|p| p.at((pose[i].0, pose[i].1))) else {
        return false;
    };
    let other = |j: usize| shape.pills[j].map(|p| p.at((pose[j].0, pose[j].1)));
    let loose = |j: &usize| shape.joined[i] >> j & 1 == 0;
    (0..pose.len().min(64))
        .filter(loose)
        .filter_map(other)
        .any(|p| overlap(&mine, &p) > -REST)
}

/// Every body the generator makes, laid with any key, rests on the ground with no part under it.
#[test]
fn every_body_rests_on_the_ground() {
    for (name, body) in bodies() {
        for key in KEYS {
            let lows = lows(&body, &lain(&body, key), key);
            let low = lows.iter().copied().fold(f32::INFINITY, f32::min);
            assert!(
                low > CLEAR - 1e-3,
                "{name}, key {key}: a part {low} m in the ground"
            );
            assert!(
                low < CLEAR + 1e-3,
                "{name}, key {key}: it floats {low} m over the ground"
            );
        }
    }
}

/// A dead quadruped rests each foot, its head and its tail tip on the ground, or a foot of the upper
/// side on a leg under it, its head lower than its torso, and lies no higher than it stood at the hips.
#[test]
fn the_feet_the_head_and_the_tail_lie_on_the_ground() {
    for necks in [1, 4] {
        let body = quadruped(necks, 0.35);
        let shape = Shape::stood(&body, 0);
        for key in KEYS {
            let pose = lain(&body, key);
            let lows = lows(&body, &pose, key);
            for i in ends(&shape) {
                assert!(
                    lows[i] < ON || propped(&shape, &pose, i),
                    "{necks} necks, key {key}: part {i} lies {} m up",
                    lows[i]
                );
            }
            let head = body
                .parts
                .iter()
                .position(|p| p.kind == PartKind::Head)
                .expect("a head");
            assert!(
                pose[head].0.y < pose[0].0.y,
                "{necks} necks, key {key}: the head is held up"
            );
            let high = pose.iter().map(|p| p.0.y).fold(0.0, f32::max);
            assert!(
                high < body.height,
                "{necks} necks, key {key}: a part {high} m up"
            );
        }
    }
}

/// A dead body with legs lies with every knee bent, and every leg turned at the hip away from how it
/// stood.
#[test]
fn the_legs_lie_bent() {
    for (name, body) in built().into_iter().filter(|(_, b)| !b.legs.is_empty()) {
        let shape = Shape::stood(&body, 0);
        for key in KEYS {
            let lie = locals(&lain(&body, key), &shape.parents);
            for leg in body.legs.iter().filter(|l| l.bones.len() > 1) {
                let (hip, knee) = (usize::from(leg.bones[0]), usize::from(leg.bones[1]));
                let bent = shape.axes[hip].angle_between(lie[knee].1 * shape.axes[knee]);
                assert!(bent > 0.3, "{name}, key {key}: a knee bent {bent} rad");
                let turned = lie[hip].1.angle_between(shape.held[hip].1);
                assert!(turned > 0.3, "{name}, key {key}: a hip turned {turned} rad");
            }
        }
    }
}

/// One carcass key lies the same whatever pose the animal died in, and the other side for the next key.
#[test]
fn the_same_carcass_lies_the_same() {
    let body = quadruped(2, 0.35);
    let end = |seed: u64, facing: Vec3| {
        let start = Motion::new(&body, Vec3::ZERO, facing, seed).pose(&body);
        let mut pose = Vec::new();
        Fall::new(&body, 9, &start, 9.81).pose(30.0, &mut pose);
        pose
    };
    assert_eq!(end(1, Vec3::NEG_Z), lain(&body, 9));
    assert_eq!(end(2, Vec3::X), lain(&body, 9));
    assert_eq!(lain(&body, 9), lain(&body, 9));
    assert_ne!(lain(&body, 8), lain(&body, 9));
}
