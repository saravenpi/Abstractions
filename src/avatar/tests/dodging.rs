//! The dodge roll at the speeds of the real dash: the body tucks before its trunk turns, is fully
//! tucked through the middle of the dodge, turns once over its head along the dash, keeps the way
//! it picked when the dash stops or turns, never reaches under the ground, and stands upright
//! soon after.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::FRAME;
use crate::avatar::animate::Anim;
use crate::avatar::blend::Weights;
use crate::avatar::pose::Limb;
use crate::avatar::touch::floor::lowest;
use crate::avatar::tune::SOLE_Y;
use crate::avatar::{AvatarPose, Mode};
use crate::combat::dash::speed;
use crate::combat::tune::DODGE_TIME;

/// Returns the input of a body rolling in a dodge along the flat unit `way` of its own frame,
/// `age` seconds in, at the speed of the dash then.
fn dodging(way: Vec3, age: f32) -> AvatarPose {
    AvatarPose {
        mode: Mode::Roll,
        speed: speed(age),
        struck: way * speed(age),
        dodge: DODGE_TIME,
        ..default()
    }
}

/// Returns the input of a body standing still, or of one rolling in a dodge forward `age`
/// seconds in.
fn input(rolling: bool, age: f32) -> AvatarPose {
    match rolling {
        true => dodging(Vec3::NEG_Z, age),
        false => AvatarPose::default(),
    }
}

/// A dodge forward from a standing body, frame by frame: before the first tenth of a second the
/// trunk has hardly turned, from half the dodge to its end the roll weighs at least 95
/// percent of the pose, the trunk turns one whole turn forward, and half a second after the dodge
/// the body stands upright on its feet with no turn left.
#[test]
fn a_dodge_tucks_turns_once_and_stands() {
    let mut anim = Anim {
        weights: Weights::only(Mode::Idle),
        ..default()
    };
    let frames = (DODGE_TIME / FRAME).round() as usize;
    let (mut most, mut early, mut weakest) = (0.0_f32, 0.0_f32, 1.0_f32);
    for frame in 0..frames {
        let at = frame as f32 * FRAME;
        anim.step(&input(true, at), FRAME);
        let turn = anim.clock.turn.x;
        most = most.max(turn);
        if at < 0.1 {
            early = early.max(turn.abs());
        }
        if at > DODGE_TIME / 2.0 {
            weakest = weakest.min(anim.weights.eased()[Mode::Roll as usize]);
        }
    }
    for _ in 0..30 {
        anim.step(&input(false, 0.0), FRAME);
    }
    assert!(early < 0.2, "the trunk turned {early} rad before the tuck");
    assert!(weakest > 0.95, "the roll weighed only {weakest} mid-dodge");
    assert!((most - TAU).abs() < 0.05, "the trunk turned {most} rad");
    assert_eq!(anim.clock.turn, Vec2::ZERO, "still turned");
    let pose = anim.pose;
    assert!((lowest(&pose) - SOLE_Y).abs() < 0.03, "not on its feet");
}

/// A dodge back, the back key held in first person, whose dash a wall stops a third of the way
/// through: the trunk turns once backward over its head all the way by the clock, never back the
/// other way, and stands upright after.
#[test]
fn a_dodge_back_that_stops_keeps_turning_back() {
    let mut anim = Anim {
        weights: Weights::only(Mode::Idle),
        ..default()
    };
    let frames = (DODGE_TIME / FRAME).round() as usize;
    let (mut least, mut most) = (0.0_f32, 0.0_f32);
    for frame in 0..frames {
        let dash = if frame < frames / 3 { 1.0 } else { 0.0 };
        let back = dodging(Vec3::Z * dash, frame as f32 * FRAME);
        anim.step(
            &AvatarPose {
                speed: back.speed * dash,
                ..back
            },
            FRAME,
        );
        (least, most) = (least.min(anim.clock.turn.x), most.max(anim.clock.turn.x));
    }
    for _ in 0..30 {
        anim.step(&input(false, 0.0), FRAME);
    }
    assert!(most < 0.05, "the trunk turned {most} rad forward");
    assert!(
        (least + TAU).abs() < 0.05,
        "the trunk turned {least} rad back"
    );
    assert_eq!(anim.clock.turn, Vec2::ZERO, "still turned");
}

/// A dodge to the right, as first person shows it, whose dash turns ahead a third of the way
/// through: the roll keeps the side it picked as it began and ends one whole turn over the right
/// shoulder, none over the head.
#[test]
fn a_side_dodge_keeps_its_side() {
    let mut anim = Anim {
        weights: Weights::only(Mode::Idle),
        ..default()
    };
    let frames = (DODGE_TIME / FRAME).round() as usize;
    for frame in 0..frames {
        let way = if frame < frames / 3 {
            Vec3::X
        } else {
            Vec3::NEG_Z
        };
        anim.step(&dodging(way, frame as f32 * FRAME), FRAME);
    }
    let turn = anim.clock.turn;
    assert!(
        (turn.y - TAU).abs() < 0.05,
        "turned {turn} rad, not once over the side"
    );
    assert!(turn.x.abs() < 0.05, "turned {turn} rad over the head");
}

/// Most radians the trunk of a dodge turns in one frame at 60 Hz: an even turn, where the Hermite
/// ease of 0.18.0 reached 0.44 rad, about 50 degrees a frame at 30 Hz. Paced by the distance of
/// the real dash, the fastest frame turns about 0.35 rad.
const TURN_STEP: f32 = 0.36;

/// Through the middle of a dodge the body is balled up: knees past 1.55 rad and hips past 1.45 rad,
/// where 0.18.0 held them at 1.5 and 1.3. No frame turns the trunk more than [`TURN_STEP`].
#[test]
fn a_dodge_balls_up_and_turns_evenly() {
    let mut anim = Anim {
        weights: Weights::only(Mode::Idle),
        ..default()
    };
    let frames = (DODGE_TIME / FRAME).round() as usize;
    let (mut fastest, mut last) = (0.0_f32, 0.0_f32);
    for frame in 0..frames {
        anim.step(&input(true, frame as f32 * FRAME), FRAME);
        fastest = fastest.max((anim.clock.turn.x - last).abs());
        last = anim.clock.turn.x;
        if frame == frames / 2 {
            let pose = anim.pose;
            let (knee, hip) = (pose.limb(Limb::Knee, 0), pose.limb(Limb::Hip, 0));
            assert!(
                knee > 1.55 && hip > 1.45,
                "knee {knee} rad, hip {hip} rad mid-dodge"
            );
        }
    }
    assert!(
        fastest < TURN_STEP,
        "the trunk turned {fastest} rad in a frame"
    );
}

/// Metres a part of the body may reach under the ground in a frame of the roll: the radius of the
/// smallest contact shell.
const SUNK: f32 = 0.02;

/// From standing, through a dodge forward and the half second it rises in, no part of the body
/// reaches under the ground: no frame of the blend into or out of the roll sinks a knee, a hand
/// or a shoulder.
#[test]
fn a_dodge_never_sinks_into_the_ground() {
    let mut anim = Anim {
        weights: Weights::only(Mode::Idle),
        ..default()
    };
    let frames = (DODGE_TIME / FRAME).round() as usize;
    for frame in 0..frames + 30 {
        let rolling = frame < frames;
        anim.step(&input(rolling, frame as f32 * FRAME), FRAME);
        let low = lowest(&anim.pose);
        assert!(
            low > SOLE_Y - SUNK,
            "frame {frame}: {low} m, under {SOLE_Y} m"
        );
    }
}
