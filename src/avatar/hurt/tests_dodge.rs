//! Tests that a dodge reaches the pose: the body under way in one is posed as a roll that lasts
//! the dodge, and the filler clears that mark the next frame.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::dodge::{Dodging, tumble};
use crate::avatar::fill::{Memory, observe};
use crate::avatar::{AvatarPose, Mode};
use crate::combat::tune::DODGE_TIME;
use crate::player::{Motion, Player};

/// A body dodging under a player dashing forward is posed as a roll marked with the time of the
/// dodge; the filler of the next frame clears the mark, so a roll of the landing gear never takes
/// the timing of a dodge.
#[test]
fn a_dodge_marks_its_roll_and_the_filler_clears_it() {
    let mut world = World::new();
    let motion = Motion {
        velocity: Vec3::NEG_Z * 7.0,
        grounded: true,
        ..default()
    };
    let player = world.spawn((Player, motion)).id();
    let body = world
        .spawn((AvatarPose::default(), Dodging::default(), ChildOf(player)))
        .id();
    world.run_system_once(tumble).expect("the dodge poses");
    let mut pose = *world.get::<AvatarPose>(body).expect("a pose");
    assert_eq!((pose.mode, pose.dodge), (Mode::Roll, DODGE_TIME));
    observe(
        &mut pose,
        &mut Memory::default(),
        &motion,
        (false, 1.0 / 60.0),
    );
    assert_eq!(pose.dodge, 0.0);
}
