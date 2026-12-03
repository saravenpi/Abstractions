//! Tests of how a fleck meets the ground: a chunk bounces once and rests on flat ground, slides down a
//! 25 degree slope and rests, lands on the floor of a cave rather than on the terrain over it, and a
//! drop is drawn longer the faster it flies.

use bevy::prelude::*;

use super::fly::step;
use super::rest::{Body, drawn, floor_for, meet};
use super::tune::REST;

/// Gravity of the home planet, metres per second squared.
const PULL: Vec3 = Vec3::new(0.0, -9.81, 0.0);

/// Radius of the chunk in metres.
const RADIUS: f32 = 0.05;

/// Seconds of one step.
const DT: f32 = 1.0 / 60.0;

/// Drops a chunk from `from` at `velocity` onto the plane through `point` of unit up `up`, for twenty
/// seconds or until it rests; returns where it ended, whether it bounced and rests, and how many
/// times it bounced.
fn drop_onto(from: Vec3, velocity: Vec3, (point, up): (Vec3, Vec3)) -> (Body, usize) {
    let mut body = Body {
        at: from,
        velocity,
        ..Body::default()
    };
    let mut bounces = 0;
    for _ in 0..1200 {
        if body.resting {
            break;
        }
        (body.at, body.velocity) = step(body.at, body.velocity, (PULL, 1.0), (RADIUS, DT));
        let was = body.bounced;
        let clear = (body.at - point).dot(up);
        body = meet(body, (clear, up), (PULL, RADIUS, DT));
        bounces += usize::from(body.bounced && !was);
    }
    (body, bounces)
}

/// On flat ground a chunk dropped from a metre bounces once, then comes to rest on the ground.
#[test]
fn a_chunk_bounces_once_and_rests_on_flat_ground() {
    let (body, bounces) = drop_onto(Vec3::Y, Vec3::ZERO, (Vec3::ZERO, Vec3::Y));
    assert_eq!(bounces, 1);
    assert!(body.resting && body.velocity == Vec3::ZERO);
    assert!((body.at.y - RADIUS).abs() < 0.01, "rests at {}", body.at);
    assert!(body.at.xz().length() < 0.01, "it wandered to {}", body.at);
    assert!(REST.0 > 0.0 && REST.1 > 0.0);
}

/// On a 25 degree slope, gentler than the friction angle of loose rock, a chunk dropped on it slides
/// down after its bounce, then stops on the slope and rests there.
#[test]
fn a_chunk_slides_down_a_slope_and_rests() {
    let tilt = 25.0_f32.to_radians();
    let up = Vec3::new(tilt.sin(), tilt.cos(), 0.0);
    let (body, bounces) = drop_onto(Vec3::Y * 2.0, Vec3::ZERO, (Vec3::ZERO, up));
    assert_eq!(bounces, 1);
    assert!(body.resting, "still sliding at {}", body.at);
    assert!(body.at.x > 0.3, "it did not slide down: {}", body.at);
    assert!(
        (body.at.dot(up) - RADIUS).abs() < 0.01,
        "not on the slope: {}",
        body.at
    );
}

/// With a ground plane 20 m under the terrain, as the floor of a cave is, a chunk lands on that plane;
/// a plane at the foot of a body on the surface is not taken, and the terrain is.
#[test]
fn a_chunk_in_a_cave_lands_on_its_floor() {
    let under_terrain = |p: Vec3| -p.y;
    let floor = (Vec3::new(0.0, -20.0, 0.0), Vec3::Y);
    let taken = floor_for(
        Some(floor),
        (Vec3::new(0.0, -19.0, 0.0), Vec3::Y),
        &under_terrain,
    );
    assert_eq!(taken, Some(floor));
    let foot = (Vec3::new(0.0, -0.3, 0.0), Vec3::Y);
    assert_eq!(
        floor_for(Some(foot), (Vec3::ZERO, Vec3::Y), &under_terrain),
        None
    );
    let thrown = floor_for(None, (Vec3::new(0.0, -19.0, 0.0), Vec3::Y), &under_terrain);
    assert!(
        thrown.is_some(),
        "a throw deep under the terrain keeps its own level"
    );
    let (body, _) = drop_onto(Vec3::new(0.0, -19.0, 0.0), Vec3::X, floor);
    assert!(body.resting);
    assert!(
        (body.at.y - (-20.0 + RADIUS)).abs() < 0.01,
        "landed at {}",
        body.at
    );
}

/// A drop is drawn longer the faster it flies, and as long as it is wide when it stands still.
#[test]
fn a_drop_is_drawn_longer_the_faster_it_flies() {
    assert!((drawn(0.01, 0.0) - 0.02).abs() < 1e-6);
    assert!(drawn(0.01, 10.0) > drawn(0.01, 2.0));
    assert!(drawn(0.01, 2.0) > drawn(0.01, 0.0));
}
