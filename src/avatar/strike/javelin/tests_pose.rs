//! Tests of the throwing pose: drawn back, the javelin lies along the aim ray from looking down
//! steeply to looking up steeply, the hand holds it there, in first person at the lower right of the
//! view, and every joint of both arms stays in its human range through the draw and the release.

use bevy::prelude::*;

use super::super::super::pose::{LIMB_LIMITS, Limb, Pose};
use super::super::super::rig::{Seg, globals};
use super::super::layer::Layer;
use super::super::tune::HAND_GRIP;
use super::cock::frame;
use super::pose::{Release, cocked, released};
use super::tune::{EYES, RELEASE};
use crate::craft::build::Hands;

/// The arm joints the layer sets, in the order of [`super::super::ik::reach`].
const ARM: [Limb; 3] = [Limb::Shoulder, Limb::ArmOut, Limb::Elbow];

/// Returns the eyes in the frame of the body and the unit ray of the crosshair at `pitch` radians.
fn view(pitch: f32) -> (Vec3, Vec3) {
    let ray = Vec3::new(0.0, pitch.sin(), -pitch.cos());
    let eye = Vec3::from_array(EYES.0) + frame(ray) * Vec3::from_array(EYES.1);
    (eye, ray)
}

/// Returns where the middle of the right hand sits in the frame of the body for `pose`.
fn hand(pose: &Pose) -> Vec3 {
    let bones = globals(pose);
    bones[Seg::HandR as usize].transform_point(Vec3::new(0.0, -HAND_GRIP, 0.0))
}

/// Asserts that the arms of `layer` are inside the limits of their joints.
fn human(layer: &Layer, what: &str) {
    for arm in layer.arms.iter().chain([&layer.free]).flatten() {
        for (joint, value) in ARM.into_iter().zip(arm) {
            let (low, high) = LIMB_LIMITS[joint as usize];
            assert!((low..=high).contains(value), "{what}: {joint:?} {value}");
        }
    }
}

/// For pitches from -60° to +60°, in third and first person, the drawn shaft lies within 5° of the
/// aim ray, the hand holds the grip, and in first person the grip sits at the lower right ahead of
/// the eyes.
#[test]
fn the_drawn_javelin_lies_along_the_aim() {
    for degrees in (-60..=60).step_by(10) {
        let (eye, ray) = view((degrees as f32).to_radians());
        for first in [false, true] {
            let (key, way) = cocked((eye + ray * 40.0, 1.0), first);
            let angle = way.angle_between(ray).to_degrees();
            assert!(
                angle < 5.0,
                "{degrees}°, first {first}: {angle}° off the ray"
            );
            let layer = Layer::held(&key, Hands::One, [true; 2]);
            let held = hand(&layer.apply(Pose::default()));
            let chest = globals(&layer.apply(Pose::default()))[Seg::Torso as usize];
            let miss = held.distance(chest.transform_point(key.grip));
            assert!(
                miss < [0.04, 0.17][usize::from(first)],
                "{degrees}°, first {first}: {miss}"
            );
            human(&layer, "drawn");
            let seen = frame(ray).inverse() * (held - eye);
            assert!(
                !first || (seen.x > 0.05 && seen.y < -0.05 && seen.z < 0.0),
                "{degrees}°: {seen}"
            );
        }
    }
}

/// Through the whole draw and the whip after it, at every pitch, the shoulder, the lift and the
/// elbow of both arms stay inside their human limits, and the whip fades to nothing.
#[test]
fn the_arms_stay_human_through_draw_and_release() {
    for degrees in [-60.0_f32, -20.0, 0.0, 30.0, 60.0] {
        let (eye, ray) = view(degrees.to_radians());
        let at = eye + ray * 30.0;
        for step in 0..=10 {
            let (key, _) = cocked((at, step as f32 / 10.0), false);
            human(&Layer::held(&key, Hands::One, [true; 2]), "draw");
        }
        let (whip, fade) = RELEASE;
        for step in 0..=12 {
            let age = (whip + fade) * step as f32 / 12.0;
            let release = Release {
                at,
                share: 1.0,
                age,
                heft: 0.3,
            };
            if let Some(layer) = released(&release, [true; 2], false, 1.0) {
                human(&layer, "release");
            }
        }
        let gone = Release {
            at,
            share: 1.0,
            age: whip + fade,
            heft: 0.3,
        };
        assert!(released(&gone, [true; 2], false, 1.0).is_none());
    }
}

/// Let go at full draw, the body goes on from the coiled stance of the draw instead of dropping it:
/// at the let-go the legs stand cocked as the draw left them, and by the end of the whip the weight
/// has come off the back foot and the body leans into the throw.
#[test]
fn the_body_steps_through_the_throw() {
    let (whip, _) = RELEASE;
    let layer = |age: f32| {
        let release = Release {
            at: Vec3::new(0.0, 0.0, -30.0),
            share: 1.0,
            age,
            heft: 0.3,
        };
        released(&release, [true; 2], false, 1.0).expect("still whipping")
    };
    let (start, end) = (layer(0.0), layer(whip));
    assert!((start.coil + 1.0).abs() < 1e-5, "{}", start.coil);
    assert!(
        start.legs > 0.99 && end.legs > 0.99,
        "{} {}",
        start.legs,
        end.legs
    );
    let (lean, back) = (start.stance.lean, start.stance.feet[1].ahead);
    assert!(end.stance.lean > lean + 0.05, "{lean} {}", end.stance.lean);
    assert!(
        end.stance.feet[1].ahead > back,
        "{back} {}",
        end.stance.feet[1].ahead
    );
}
