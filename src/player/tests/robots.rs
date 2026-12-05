//! Another player's robot is solid: the body walks into it and stops against it cleanly, with no
//! overlap, no jitter, no pop, and walks away from it again.

use bevy::prelude::*;

use super::climbing::{FLOOR, SOLES, stage, walk};
use crate::player::{BODY_RADIUS, puppet_body};

/// Metres ahead of the body at which the other robot stands in its way.
const AHEAD: f32 = 3.0;

/// Metres two bodies may sink into each other.
const SKIN: f32 = 0.02;

/// Metres a body resting against another may move in one frame.
const STILL: f32 = 0.001;

/// Metres a body may move in one frame at most.
const POP: f32 = 0.5;

/// Returns the stage with another player's robot standing `AHEAD` metres ahead of the body.
fn staged() -> App {
    let mut app = stage(30.0);
    let at = Transform::from_xyz(0.0, FLOOR + SOLES, -AHEAD);
    app.world_mut().spawn((puppet_body(), at));
    app
}

/// Returns how far ahead the body stands in each of `frames`.
fn ahead(frames: &[(Transform, crate::player::Motion, Vec3)]) -> Vec<f32> {
    frames.iter().map(|f| -f.0.translation.z).collect()
}

/// Walking into another robot for three seconds stops the body against it: it never sinks in by more
/// than [`SKIN`], never jumps by more than [`POP`] a frame, and rests still against it.
#[test]
fn the_body_stops_cleanly_against_another_robot() {
    let mut app = staged();
    let way = ahead(&walk(&mut app, 1.0, 90));
    let stop = AHEAD - 2.0 * BODY_RADIUS + SKIN;
    assert!(
        way.iter().all(|z| *z <= stop),
        "the body sank into the robot: {way:?}"
    );
    assert!(
        way.windows(2).all(|w| (w[1] - w[0]).abs() < POP),
        "the body popped"
    );
    let rest = &way[way.len() - 20..];
    assert!(
        rest.windows(2).all(|w| (w[1] - w[0]).abs() < STILL),
        "the body jitters: {rest:?}"
    );
    assert!(
        *rest.last().expect("frames") > stop - 0.2,
        "the body stopped short"
    );
}

/// A body pressed against another robot walks away from it.
#[test]
fn the_body_leaves_another_robot() {
    let mut app = staged();
    walk(&mut app, 1.0, 90);
    let back = ahead(&walk(&mut app, -1.0, 45));
    let (first, last) = (back[0], *back.last().expect("frames"));
    assert!(
        first - last > 1.0,
        "the body stuck to the robot: {first} to {last}"
    );
}
