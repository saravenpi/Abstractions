//! A jump takes off at the velocity the body walked at that moment and nothing more, the way it
//! walked: up a slope, down a slope and on a stair, where the speed kept along the ground is
//! not the speed over it.

use bevy::prelude::*;

use super::climbing::{FLOOR, SOLES, put, stage, stair};
use super::hill_slopes::spawn_ramp;
use super::stage::body;
use crate::gear::{Gear, Mode};
use crate::player::walk::WALK_SPEED;
use crate::sim::{Intent, IntentOf, PlayerId};

/// Frames a second of the stages of these tests.
pub(super) const FPS: f64 = 30.0;

/// Frames over which the walking velocity is measured before a jump.
const SPAN: usize = 5;

/// Angle of the ramps in degrees.
const SLOPE: f32 = 30.0;

/// The walk straight ahead, along -Z.
pub(super) const AHEAD: Intent = Intent::Move {
    forward: 1.0,
    strafe: 0.0,
};

/// One frame of the body: its pose, its motion and its gear.
pub(super) type Seen = (Transform, crate::player::Motion, Gear);

/// Runs `frames` frames, each asking `intents` of the local body, and returns it after each.
pub(super) fn run(app: &mut App, intents: &[Intent], frames: usize) -> Vec<Seen> {
    (0..frames)
        .map(|_| {
            for &intent in intents {
                let player = PlayerId::LOCAL;
                app.world_mut().write_message(IntentOf { player, intent });
            }
            app.update();
            body(app, PlayerId::LOCAL)
        })
        .collect()
}

/// Returns the velocity over the ground, laid flat, the body of `track` went at over its last
/// [`SPAN`] frames, stepped at `fps` frames a second. Checks that it stood on the ground then.
pub(super) fn walked(track: &[Seen], fps: f64) -> Vec3 {
    let last = track.len() - 1;
    assert!(track[last - SPAN..].iter().all(|seen| seen.1.grounded));
    let went = track[last].0.translation - track[last - SPAN].0.translation;
    (went * fps as f32 / SPAN as f32).with_y(0.0)
}

/// Jumps with `way` held and returns the velocity the body takes off with, laid flat.
pub(super) fn leap(app: &mut App, way: Intent) -> Vec3 {
    let (_, motion, gear) = run(app, &[way, Intent::Jump], 1)[0];
    let shown = format!("no jump: {motion:?}");
    assert!(motion.velocity.y > 3.0 && !motion.grounded, "{shown}");
    assert_eq!(gear.state.mode, Mode::Off);
    motion.velocity.with_y(0.0)
}

/// Checks that the body took off at `took` no faster than it walked at `walk`, by 3 percent
/// and 5 cm/s at most, and within 3 degrees of the way it walked.
pub(super) fn only(took: Vec3, walk: Vec3, what: &str) {
    let shown = format!("{what}: walked at {walk}, took off at {took}");
    assert!(walk.length() > 1.0, "{shown}");
    assert!(took.length() <= walk.length() * 1.03 + 0.05, "{shown}");
    let way = took.normalize_or_zero().dot(walk.normalize_or_zero());
    assert!(way > 3.0_f32.to_radians().cos(), "{shown}");
}

/// Walking up a 30 degree slope, the body moves over the ground slower than along it; a jump
/// takes off at the speed it went over the ground, not at its speed along the slope.
#[test]
fn a_jump_up_a_slope_takes_off_at_the_walking_velocity() {
    let mut app = stage(FPS);
    spawn_ramp(app.world_mut(), SLOPE);
    run(&mut app, &[], 5);
    let track = run(&mut app, &[AHEAD], 45);
    let climbed = track[track.len() - 1].0.translation.y - FLOOR - SOLES;
    assert!(climbed > 1.0, "never on the slope: {climbed} m up");
    let walk = walked(&track, FPS);
    only(leap(&mut app, AHEAD), walk, "up a slope");
}

/// Walking down a 30 degree slope, a jump takes off at the speed the body went over the
/// ground, not at its speed along the slope.
#[test]
fn a_jump_down_a_slope_takes_off_at_the_walking_velocity() {
    let mut app = stage(FPS);
    spawn_ramp(app.world_mut(), SLOPE);
    let ground = FLOOR + 6.0 * SLOPE.to_radians().tan();
    put(&mut app, Vec3::new(0.0, ground + SOLES + 0.3, -8.0));
    run(&mut app, &[], 20);
    let back = Intent::Move {
        forward: -1.0,
        strafe: 0.0,
    };
    let track = run(&mut app, &[back], 30);
    let height = track[track.len() - 1].0.translation.y - FLOOR - SOLES;
    assert!(height > 0.5, "off the slope: {height} m up");
    let walk = walked(&track, FPS);
    only(leap(&mut app, back), walk, "down a slope");
}

/// Halfway up a stair, just after a step, a jump takes off at no more than the walking speed,
/// straight ahead: climbing a step stores no speed.
#[test]
fn a_jump_on_a_stair_takes_off_at_the_walking_velocity() {
    let mut app = stage(FPS);
    stair(&mut app, 1.5, 10);
    let track = run(&mut app, &[AHEAD], 40);
    let (transform, ..) = track[track.len() - 1];
    let up = transform.translation.y - FLOOR - SOLES;
    assert!(up > 0.5, "not on the stair: {up} m up");
    only(
        leap(&mut app, AHEAD),
        Vec3::NEG_Z * WALK_SPEED,
        "on a stair",
    );
}
