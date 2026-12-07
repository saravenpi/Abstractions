//! Tests of a cave animal in a fight with no turn to attack: once it has closed to its strike it
//! circles the robot instead of standing.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};

use super::fixtures::quadruped_with;
use super::{Detail, Motion};
use crate::fauna::react::Mood;
use crate::fauna::senses::Stance;
use crate::fauna::steer::{Aim, Pace, finish, wish};
use crate::fauna::tune::GUARD;

/// Seconds per step.
const DT: f32 = 1.0 / 30.0;

/// Metres from its root within which the attack of the test animal reaches.
const STRIKE: f32 = 1.5;

/// Returns the pace of an animal of 8 m/s top speed going for a robot standing at `robot` on flat dry
/// ground.
fn pace(robot: Vec3) -> Pace {
    Pace {
        gravity: 9.81,
        top: 8.0,
        detail: Detail::Full,
        strike: STRIKE,
        sea: f32::NEG_INFINITY,
        robot: (robot, false),
    }
}

/// Returns the mood of an animal going for a robot at `robot` with no turn to attack.
fn going_for(robot: Vec3) -> Mood {
    Mood {
        alarm: 1.0,
        threat: robot,
        stance: Stance::Attack,
        ..Mood::default()
    }
}

/// A cave animal going for a robot, already at its strike and holding no turn to attack, walks more
/// than two metres in three seconds and stays within [`GUARD`] metres of its strike.
#[test]
fn a_cave_animal_at_its_strike_with_no_turn_circles() {
    let body = quadruped_with(1, 0.4);
    let robot = Vec3::new(STRIKE, 0.0, 0.0);
    let mut motion = Motion::new(&body, Vec3::ZERO, Vec3::X, 23);
    let (mood, pace) = (going_for(robot), pace(robot));
    let aim = Aim {
        place: Vec3::ZERO,
        flow: Vec3::ZERO,
        excite: 1.0,
    };
    let flat = |_: Vec2| 0.0;
    let mut walked = 0.0;
    for _ in 0..90 {
        let (velocity, look) = wish(&motion, &body, (&aim, &mood, true), &pace, &flat);
        let drive = finish(
            (&motion, &body),
            (velocity.with_y(0.0), look),
            (pace, 1.0),
            &flat,
        );
        let was = motion.root.at;
        motion.step(&body, &drive, &flat, DT);
        walked += (motion.root.at - was).xz().length();
    }
    let gap = (robot - motion.root.at).xz().length();
    assert!(walked > 2.0, "walked {walked} m");
    assert!(gap < STRIKE + GUARD, "drifted {gap} m from the robot");
}
