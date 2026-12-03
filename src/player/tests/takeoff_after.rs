//! A jump after a glide, a shove or a hull takes off at the velocity the body walks at by then,
//! with nothing left of the speed it had before, and wings opened from a jump start from it.

use bevy::prelude::*;

use super::climbing::stage;
use super::riding::{self, aloft, fly, ridden, straight};
use super::takeoff::{AHEAD, FPS, leap, only, run, walked};
use crate::gear::{FlightState, Gear, Mode, Servo};
use crate::player::{Motion, Player};
use crate::sim::Intent;

/// The walk to the right, along +X: across the way the body went before.
const ASIDE: Intent = Intent::Move {
    forward: 0.0,
    strafe: 1.0,
};

/// Runs frames with nothing asked until the body stands with its gear off and its wings
/// folded, at most `most` of them.
fn settle(app: &mut App, most: usize) {
    let stands = (0..most).any(|_| {
        let (_, motion, gear) = run(app, &[], 1)[0];
        motion.grounded && gear.state.mode == Mode::Off && !motion.wings
    });
    assert!(stands, "never stood after {most} frames");
}

/// Puts the body half a metre over the floor of the stage, gliding at `velocity` with its wings
/// open.
fn glide(app: &mut App, velocity: Vec3) {
    let world = app.world_mut();
    let mut bodies =
        world.query_filtered::<(&mut Transform, &mut Motion, &mut Gear), With<Player>>();
    for (mut transform, mut motion, mut gear) in bodies.iter_mut(world) {
        transform.translation.y += 0.5;
        (motion.velocity, motion.wings, motion.grounded) = (velocity, true, false);
        let pitch = velocity.y.atan2(-velocity.z);
        gear.state = FlightState {
            mode: Mode::Glide,
            velocity,
            wings: 1.0,
            prone: 1.0,
            pitch,
            servo: Servo {
                climb: pitch,
                ..default()
            },
            ..FlightState::default()
        };
    }
}

/// A glide landed at 14 m/s along -Z slides and hands over to the walk; walked a second to the
/// right, a jump takes off at the walk, with nothing left of the glide.
#[test]
fn a_jump_after_a_glide_takes_off_at_the_walking_velocity() {
    let mut app = stage(FPS);
    run(&mut app, &[], 5);
    glide(&mut app, Vec3::new(0.0, -3.0, -14.0));
    settle(&mut app, 300);
    let track = run(&mut app, &[ASIDE], 30);
    only(leap(&mut app, ASIDE), walked(&track, FPS), "after a glide");
}

/// A blow adds 8 m/s along +X to the velocity, as `avatar::hurt::shove` does; walked
/// two thirds of a second ahead, a jump takes off at the walk, with nothing left of the blow.
#[test]
fn a_jump_after_a_shove_takes_off_at_the_walking_velocity() {
    let mut app = stage(FPS);
    run(&mut app, &[], 5);
    let world = app.world_mut();
    let mut bodies = world.query_filtered::<&mut Motion, With<Player>>();
    for mut motion in bodies.iter_mut(world) {
        motion.velocity += Vec3::X * 8.0;
    }
    let track = run(&mut app, &[AHEAD], 20);
    only(leap(&mut app, AHEAD), walked(&track, FPS), "after a shove");
}

/// A body that walks off a hull flying at 20 m/s along +X falls with its speed, lands and
/// slides; walked a second ahead, a jump takes off at the walk, with nothing left of the hull.
#[test]
fn a_jump_after_leaving_a_hull_takes_off_at_the_walking_velocity() {
    let (mut app, hull) = aloft();
    let pose = straight(20.0);
    fly((&mut app, hull), (&pose, 0.0), (0, 10));
    let mut frame = 10;
    while ridden(&mut app).is_some() && frame < 400 {
        fly((&mut app, hull), (&pose, 1.0), (frame, 1));
        frame += 1;
    }
    assert!(frame < 400, "the body never left the deck");
    settle(&mut app, 600);
    let track = run(&mut app, &[AHEAD], 60);
    let walk = walked(&track, riding::FPS);
    only(leap(&mut app, AHEAD), walk, "after leaving a hull");
}

/// Wings opened three frames after a running jump take over at the speed of the jump, the way
/// it went: no more than it, and within 3 degrees of it.
#[test]
fn wings_opened_from_a_jump_start_from_the_jump() {
    let mut app = stage(FPS);
    run(&mut app, &[], 5);
    run(&mut app, &[AHEAD], 30);
    let took = leap(&mut app, AHEAD);
    run(&mut app, &[AHEAD], 3);
    let (_, motion, gear) = run(&mut app, &[AHEAD, Intent::Wings], 1)[0];
    let shown = format!("took off at {took}, the wings at {:?}", gear.state);
    let opened = motion.wings && !motion.grounded && gear.state.mode.winged();
    assert!(opened, "{shown}");
    let flat = gear.state.velocity.with_y(0.0);
    assert!(flat.length() <= took.length() + 0.3, "{shown}");
    let way = flat.normalize_or_zero().dot(took.normalize_or_zero());
    assert!(way > 3.0_f32.to_radians().cos(), "{shown}");
}
