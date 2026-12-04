//! Limping: a hurt leg strides shorter, but both boots stay on the ground the walk planted them on.

use bevy::prelude::*;

use crate::avatar::AvatarPose;
use crate::avatar::animate::Anim;
use crate::avatar::fill::{Memory, observe};
use crate::avatar::hurt::limp::limp;
use crate::avatar::rig::{Seg, globals};
use crate::condition::{Condition, Part};
use crate::player::Motion;

/// Returns the lowest height each boot reaches over two seconds of walking at `speed`, after a
/// second to settle, for a body in `condition`.
fn lowest_boots(speed: f32, condition: &Condition) -> [f32; 2] {
    let (mut input, mut memory, mut anim) =
        (AvatarPose::default(), Memory::default(), Anim::default());
    let ground = Motion {
        velocity: Vec3::new(0.0, 0.0, -speed),
        grounded: true,
        ..default()
    };
    let mut low = [f32::MAX; 2];
    for frame in 0..180 {
        observe(&mut input, &mut memory, &ground, (false, 1.0 / 60.0));
        let pose = limp(anim.step(&input, 1.0 / 60.0), condition, input.speed);
        let bones = globals(&pose);
        for (side, seg) in [Seg::BootL, Seg::BootR].into_iter().enumerate() {
            if frame >= 60 {
                low[side] = low[side].min(bones[seg as usize].translation.y);
            }
        }
    }
    low
}

/// A hurt leg at a stand, a walk and a run keeps each boot within a centimetre of where a sound
/// leg puts it: halving the solved joints of the leg once drove its boot 8 cm into the ground,
/// and the robot looked as if it walked tilted.
#[test]
fn a_limping_robot_keeps_its_boots_on_the_ground() {
    let mut hurt = Condition::default();
    hurt.hurt(Part::LegR, 1.0e6, true);
    for speed in [0.0, 1.5, 3.5] {
        let (sound, limping) = (
            lowest_boots(speed, &Condition::default()),
            lowest_boots(speed, &hurt),
        );
        for side in 0..2 {
            let sunk = sound[side] - limping[side];
            assert!(sunk.abs() < 0.01, "boot {side} at {speed} m/s: {sunk} m");
        }
    }
}
