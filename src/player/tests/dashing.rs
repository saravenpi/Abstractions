//! The dash of a dodge in the real controller: it covers its reach on flat ground from a stand and
//! from a run, the way it was sent, runs on from it while a key is held, and stops at a wall.

use bevy::prelude::*;

use super::climbing::{block, stage};
use super::stage::body;
use crate::combat::tune::{DODGE_REACH, DODGE_TIME};
use crate::player::{BODY_RADIUS, Dash, Motion, Player};
use crate::sim::{Intent, IntentOf, PlayerId};

/// Frames a dash lasts at 30 frames a second.
const FRAMES: usize = (DODGE_TIME * 30.0 + 0.5) as usize;

/// Metres the reach of a dash may miss by.
const NEAR: f32 = 0.25;

/// Walks straight ahead.
const AHEAD: Intent = Intent::Move {
    forward: 1.0,
    strafe: 0.0,
};

/// Runs `frames` frames with `asked` held and returns where the body is and how it moves after
/// each.
fn run(app: &mut App, frames: usize, asked: &[Intent]) -> Vec<(Vec3, Motion)> {
    let mut seen = Vec::with_capacity(frames);
    for _ in 0..frames {
        for &intent in asked {
            let player = PlayerId::LOCAL;
            app.world_mut().write_message(IntentOf { player, intent });
        }
        app.update();
        let (transform, motion, _) = body(app, PlayerId::LOCAL);
        seen.push((transform.translation, motion));
    }
    seen
}

/// Starts a dash along the flat `way`, as the dodge key does.
fn dash(app: &mut App, way: Vec3) {
    let world = app.world_mut();
    let mut bodies = world.query_filtered::<&mut Motion, With<Player>>();
    for mut motion in bodies.iter_mut(world) {
        motion.feet.dash = Some(Dash::new(way));
    }
}

/// Returns where the body stands now.
fn at(app: &mut App) -> Vec3 {
    body(app, PlayerId::LOCAL).0.translation
}

/// From a stand with no key held, a dash ahead covers its reach on flat ground in its time, ahead,
/// fastest on its first frame and slower each frame after, then the body stops within a third of
/// a metre more.
#[test]
fn a_dash_from_a_stand_covers_its_reach() {
    let mut app = stage(30.0);
    run(&mut app, 15, &[]);
    let from = at(&mut app);
    dash(&mut app, Vec3::NEG_Z);
    let frames = run(&mut app, FRAMES, &[]);
    let went = frames[FRAMES - 1].0 - from;
    assert!((went.length() - DODGE_REACH).abs() < NEAR, "went {went}");
    assert!(went.normalize().dot(Vec3::NEG_Z) > 0.99, "went {went}");
    let speeds: Vec<f32> = frames.iter().map(|f| f.1.velocity.length()).collect();
    assert!(speeds.windows(2).all(|w| w[1] <= w[0] + 1e-3), "{speeds:?}");
    assert!(speeds[0] > 2.0 * speeds[FRAMES - 1], "{speeds:?}");
    run(&mut app, 30, &[]);
    let rest = at(&mut app) - from;
    assert!(rest.length() < DODGE_REACH + 0.35, "slid on to {rest}");
}

/// From a sprint, a dash to the right covers its reach to the right, whatever the run carried,
/// and the run held through it picks up again after it: momentum is kept, the body never stops.
#[test]
fn a_dash_from_a_run_goes_its_way_and_runs_on() {
    let mut app = stage(30.0);
    run(&mut app, 15, &[]);
    run(&mut app, 30, &[AHEAD, Intent::Boost]);
    let from = at(&mut app);
    dash(&mut app, Vec3::X);
    let frames = run(&mut app, FRAMES, &[AHEAD, Intent::Boost]);
    let went = frames[FRAMES - 1].0 - from;
    assert!((went.length() - DODGE_REACH).abs() < NEAR, "went {went}");
    assert!(went.normalize().dot(Vec3::X) > 0.99, "went {went}");
    let after = run(&mut app, 15, &[AHEAD, Intent::Boost]);
    let slowest = after
        .iter()
        .map(|f| f.1.velocity.length())
        .fold(f32::MAX, f32::min);
    assert!(slowest > 2.5, "the run stopped at {slowest} m/s");
    assert!(after[14].1.velocity.length() > 7.0, "never ran on");
}

/// A dash at a wall 2 m ahead stops against it: the body never passes into it, on any frame.
#[test]
fn a_dash_stops_at_a_wall() {
    let mut app = stage(30.0);
    block(&mut app, (2.0, 4.0), 2.0);
    run(&mut app, 15, &[]);
    dash(&mut app, Vec3::NEG_Z);
    let frames = run(&mut app, FRAMES + 10, &[]);
    let nearest = frames.iter().map(|f| f.0.z).fold(f32::MAX, f32::min);
    assert!(
        nearest > -2.0 + BODY_RADIUS - 0.03,
        "passed into the wall at {nearest}"
    );
    assert!(nearest < -1.0, "never reached the wall: {nearest}");
}
