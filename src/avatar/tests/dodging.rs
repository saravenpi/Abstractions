//! The dodge roll: the body tucks before its trunk turns, is fully tucked through the middle of
//! the dodge, turns once over its head along the dash as the body turns into it, keeps that way
//! when the dash stops, and stands upright soon after.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::FRAME;
use crate::avatar::animate::Anim;
use crate::avatar::blend::Weights;
use crate::avatar::pose::Limb;
use crate::avatar::touch::floor::lowest;
use crate::avatar::tune::SOLE_Y;
use crate::avatar::{AvatarPose, Mode};
use crate::combat::tune::DODGE_TIME;

/// Speed of the dash of a dodge forward in this test, in metres per second.
const DASH: f32 = 7.0;

/// Returns the input of a body standing still, or of one rolling in a dodge forward.
fn input(rolling: bool) -> AvatarPose {
    match rolling {
        true => AvatarPose {
            mode: Mode::Roll,
            speed: DASH,
            struck: Vec3::NEG_Z * DASH,
            dodge: DODGE_TIME,
            ..default()
        },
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
        anim.step(&input(true), FRAME);
        let (at, turn) = (frame as f32 * FRAME, anim.clock.turn.x);
        most = most.max(turn);
        if at < 0.1 {
            early = early.max(turn.abs());
        }
        if at > DODGE_TIME / 2.0 {
            weakest = weakest.min(anim.weights.eased()[Mode::Roll as usize]);
        }
    }
    for _ in 0..30 {
        anim.step(&input(false), FRAME);
    }
    assert!(early < 0.2, "the trunk turned {early} rad before the tuck");
    assert!(weakest > 0.95, "the roll weighed only {weakest} mid-dodge");
    assert!((most - TAU).abs() < 0.05, "the trunk turned {most} rad");
    assert_eq!(anim.clock.turn, Vec2::ZERO, "still turned");
    let pose = anim.pose;
    assert!((lowest(&pose) - SOLE_Y).abs() < 0.03, "not on its feet");
}

/// A dodge back with no key held, whose dash stops a third of the way through: the trunk turns
/// once backward over its head all the way, never back the other way, and stands upright after.
#[test]
fn a_dodge_back_that_stops_keeps_turning_back() {
    let mut anim = Anim {
        weights: Weights::only(Mode::Idle),
        ..default()
    };
    let frames = (DODGE_TIME / FRAME).round() as usize;
    let (mut least, mut most) = (0.0_f32, 0.0_f32);
    for frame in 0..frames {
        let dash = if frame < frames / 3 { DASH } else { 0.0 };
        let back = AvatarPose {
            speed: dash,
            struck: Vec3::Z * dash,
            ..input(true)
        };
        anim.step(&back, FRAME);
        (least, most) = (least.min(anim.clock.turn.x), most.max(anim.clock.turn.x));
    }
    for _ in 0..30 {
        anim.step(&input(false), FRAME);
    }
    assert!(most < 0.05, "the trunk turned {most} rad forward");
    assert!(
        (least + TAU).abs() < 0.05,
        "the trunk turned {least} rad back"
    );
    assert_eq!(anim.clock.turn, Vec2::ZERO, "still turned");
}

/// A dodge to the right whose body turns into the dash a third of the way through, as the robot
/// does in third person: the roll follows it and ends one whole turn forward, none to the side.
#[test]
fn a_side_dodge_follows_the_body_into_the_dash() {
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
        let side = AvatarPose {
            struck: way * DASH,
            ..input(true)
        };
        anim.step(&side, FRAME);
    }
    let turn = anim.clock.turn;
    assert!(
        (turn.x - TAU).abs() < 0.05,
        "turned {turn} rad, not once forward"
    );
    assert!(turn.y.abs() < 0.05, "turned {turn} rad, still to the side");
}

/// Most radians the trunk of a dodge turns in one frame at 60 Hz: an even turn, where the Hermite
/// ease of 0.18.0 reached 0.44 rad, about 50 degrees a frame at 30 Hz.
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
        anim.step(&input(true), FRAME);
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
