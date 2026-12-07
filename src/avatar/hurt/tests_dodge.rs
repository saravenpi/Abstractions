//! Tests that a dodge reaches the pose: the body under way in one is posed as a roll that lasts
//! the dodge, and the filler clears that mark the next frame; and that a dodge keeps its
//! invulnerability short and its recovery whole.

use std::time::Duration;

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::dodge::{Dodging, settle, tumble};
use crate::avatar::fill::{Memory, observe};
use crate::avatar::{AvatarPose, Mode};
use crate::combat::tune::{DODGE_IFRAMES, DODGE_RECOVERY, DODGE_TIME};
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

/// Returns the dodges of `world` after `frames` more frames of a sixtieth of a second, aged by
/// the settle of the game.
fn aged(world: &mut World, frames: usize) -> Option<Dodging> {
    for _ in 0..frames {
        let mut time = world.resource_mut::<Time>();
        time.advance_by(Duration::from_secs_f32(1.0 / 60.0));
        world.run_system_once(settle).expect("the dodge ages");
    }
    world.query::<&Dodging>().iter(world).next().copied()
}

/// No blow touches a dodge only inside its window, the dash ends after it, and the dodge stays on
/// the body through its recovery, so no other dodge starts, then lets go of it.
#[test]
fn a_dodge_holds_its_window_and_its_recovery() {
    let mut world = World::new();
    world.init_resource::<Time>();
    world.spawn(Dodging::default());
    assert!(Dodging::default().untouchable());
    let window = (DODGE_IFRAMES[1] * 60.0).round() as usize;
    let early = aged(&mut world, window - 1).expect("the dodge");
    assert!(early.untouchable() && early.dashing(), "{early:?}");
    let late = aged(&mut world, 2).expect("the dodge");
    assert!(!late.untouchable() && late.dashing(), "{late:?}");
    let dashed = ((DODGE_TIME - DODGE_IFRAMES[1]) * 60.0).round() as usize;
    let recovering = aged(&mut world, dashed + 1).expect("the dodge recovers");
    assert!(!recovering.dashing() && !recovering.untouchable());
    let rest = (DODGE_RECOVERY * 60.0).round() as usize;
    assert!(
        aged(&mut world, rest - 2).is_some(),
        "the recovery ended early"
    );
    assert!(aged(&mut world, 4).is_none(), "the dodge never ended");
}
