//! The body on sloped ground: a slide skids on the feet, a landing counts only the speed into the
//! ground, and planted feet stand on the ground read under each of them.

use bevy::prelude::*;

use super::FRAME;
use crate::avatar::fill::{Memory, classify, observe};
use crate::avatar::gait::Foot;
use crate::avatar::ground::Stance;
use crate::avatar::rig::{Seg, globals};
use crate::avatar::soles::planted_on;
use crate::avatar::tune::{ANKLE_RISE, SOLE_Y};
use crate::avatar::{AvatarPose, Mode};
use crate::player::{Feet, Motion};

/// Returns the unit normal of ground falling away at `degrees` along -Z.
fn falling(degrees: f32) -> Vec3 {
    Quat::from_rotation_x(-degrees.to_radians()) * Vec3::Y
}

/// A body sliding down ground too steep to stand on skids, never falls, and the skid is told
/// the way it slides.
#[test]
fn a_slide_skids_and_never_falls() {
    let motion = Motion {
        velocity: Vec3::new(0.0, -4.0, -3.0),
        feet: Feet {
            sliding: true,
            ..default()
        },
        ..default()
    };
    assert_eq!(classify(&motion, false), Mode::Skid);
    let (mut pose, mut memory) = (AvatarPose::default(), Memory::default());
    observe(&mut pose, &mut memory, &motion, (false, FRAME));
    assert_eq!(pose.mode, Mode::Skid);
    assert!(pose.struck.z < 0.0, "{:?}", pose.struck);
}

/// Returns how hard a body that moved at `moving` lands on ground of unit normal `normal`.
fn landed(moving: Vec3, normal: Vec3) -> f32 {
    let (mut pose, mut memory) = (AvatarPose::default(), Memory::default());
    let air = Motion {
        velocity: moving,
        ..default()
    };
    observe(&mut pose, &mut memory, &air, (false, FRAME));
    let stood = Motion {
        grounded: true,
        velocity: moving.with_y(0.0),
        feet: Feet {
            normal,
            ..default()
        },
        ..default()
    };
    observe(&mut pose, &mut memory, &stood, (false, FRAME));
    pose.landed_hard
}

/// Running fast down a 30 degree slope onto it is no hard landing, while dropping onto the same
/// slope at the same speed is: only the speed into the ground counts.
#[test]
fn a_landing_counts_only_the_speed_into_the_ground() {
    let normal = falling(30.0);
    let along = (normal * normal.y - Vec3::Y).normalize() * 20.0;
    assert!(landed(along, normal) < 0.05, "{}", landed(along, normal));
    assert!(landed(Vec3::NEG_Y * 20.0, normal) > 0.5);
}

/// Planted feet on ground that lies higher under the left foot and rises ahead stand on it: each
/// ankle sits on the ground under it within two centimetres, and each boot lies along the slope,
/// toes up.
#[test]
fn planted_feet_stand_on_the_ground_under_each() {
    let foot = |ahead: f32| Foot {
        ahead,
        lift: 0.0,
        planted: true,
    };
    let stance = Stance {
        feet: [foot(0.15), foot(-0.15)],
        ..Stance::default()
    };
    let ground = [Vec2::new(0.06, 0.3), Vec2::new(-0.1, 0.3)];
    let frames = globals(&planted_on(&stance, ground));
    for (side, boot) in [Seg::BootL, Seg::BootR].into_iter().enumerate() {
        let ankle = frames[boot as usize];
        let floor = ground[side].x + ground[side].y * stance.feet[side].ahead;
        let off = ankle.translation.y - (SOLE_Y + ANKLE_RISE + floor);
        assert!(off.abs() < 0.02, "side {side}: {off} m off its ground");
        let toes = ankle.rotation * Vec3::NEG_Z;
        let pitch = toes.y.atan2(-toes.z);
        let want = 0.3_f32.atan();
        assert!((pitch - want).abs() < 0.03, "side {side}: pitch {pitch}");
    }
}
