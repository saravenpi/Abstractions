//! Tests of a flight the player can follow: an animal fleeing a robot that circles it close turns
//! smoothly away instead of jittering back and forth.

use bevy::math::{Vec2, Vec3};

use super::rig::{DT, Lab};
use crate::fauna::react::Mood;
use crate::fauna::senses::Stance;

/// Metres from the animal at which the robot circles it.
const RADIUS: f32 = 3.0;

/// Radians a second the robot circles at.
const SPIN: f32 = 1.5;

/// Seconds between two samples of the way the animal goes.
const SAMPLE: f32 = 0.2;

/// For 8 individuals fleeing a robot that circles 3 m off for 8 seconds, the way the animal goes
/// over one fifth of a second turns back on the way of the fifth before at most twice: the robot
/// swings slowly, so the way away from it does too.
#[test]
fn a_fleeing_walker_does_not_jitter() {
    for seed in 0..8_u64 {
        let mut lab = Lab::new(seed, Vec2::ZERO);
        let aim = Lab::aim(Vec2::new(50.0, 0.0));
        let every = (SAMPLE / DT).round() as usize;
        let (mut last, mut way, mut flips) = (lab.at(), Vec2::ZERO, 0);
        for frame in 0..(8.0 / DT) as usize {
            let turn = SPIN * frame as f32 * DT;
            let at = lab.at();
            let threat = Vec3::new(at.x - RADIUS * turn.cos(), 0.0, at.y - RADIUS * turn.sin());
            lab.beast.mood = Mood {
                alarm: 1.0,
                fleeing: true,
                threat,
                stance: Stance::Flee,
                ..Mood::default()
            };
            lab.robot = threat;
            lab.step(&aim, &|_| 0.0);
            if frame % every == every - 1 {
                let now = (lab.at() - last).normalize_or_zero();
                flips += usize::from(now.dot(way) < 0.0);
                (last, way) = (lab.at(), now);
            }
        }
        assert!(flips <= 2, "seed {seed}: turned back {flips} times");
    }
}
