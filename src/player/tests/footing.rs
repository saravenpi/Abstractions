//! The footing rules in the real controller: the same walk on a slope at every frame rate and a
//! slope too steep to stand on. The jumps are in `leaps`.

use std::time::Duration;

use avian3d::prelude::*;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

use super::stage::{app, body};
use crate::player::asks::gather;
use crate::player::controller::{Motion, drive};
use crate::player::{BODY_LENGTH, BODY_RADIUS, Player};
use crate::sim::{Intent, IntentOf, PlayerId};
use crate::space::footing::SLIDE_CAP;

/// Height of the top face of the flat ground of the stage.
pub(super) const FLAT: f32 = 10.5;

/// Height of the centre of a standing body over its soles.
pub(super) const HALF: f32 = BODY_LENGTH * 0.5 + BODY_RADIUS;

/// Returns a world stepped `fps` times a second with, when `degrees` is some, a slope 60 m long
/// falling away along -Z at that angle over the flat ground of the stage.
pub(super) fn world(fps: f64, degrees: Option<f32>) -> App {
    let mut app = app(&[(PlayerId::LOCAL, 0.0)]);
    app.add_systems(Update, (gather, drive).chain())
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / fps,
        )));
    if let Some(degrees) = degrees {
        let turn = Quat::from_rotation_x(-degrees.to_radians());
        app.world_mut().spawn((
            RigidBody::Static,
            Collider::cuboid(20.0, 1.0, 60.0),
            Transform::from_xyz(0.0, 20.0, 0.0).with_rotation(turn),
        ));
    }
    app
}

/// Returns the height of the top face of the slope of `degrees` at `z`, see [`world`].
pub(super) fn slope(degrees: f32, z: f32) -> f32 {
    let normal = Quat::from_rotation_x(-degrees.to_radians()) * Vec3::Y;
    let top = Vec3::new(0.0, 20.0, 0.0) + normal * 0.5;
    top.y - normal.z * (z - top.z) / normal.y
}

/// Puts the body at rest with its soles `over` metres over the slope of `degrees` at `z`, or
/// over the flat ground when there is no slope.
pub(super) fn put(app: &mut App, (degrees, z): (Option<f32>, f32), over: f32) {
    let ground = degrees.map_or(FLAT, |d| slope(d, z).max(FLAT));
    let world = app.world_mut();
    let mut bodies = world.query_filtered::<(&mut Transform, &mut Motion), With<Player>>();
    for (mut transform, mut motion) in bodies.iter_mut(world) {
        transform.translation = Vec3::new(0.0, ground + HALF + over, z);
        *motion = Motion::default();
    }
}

/// Runs a frame with `intents` and returns the centre of the body and its motion.
pub(super) fn frame(app: &mut App, intents: &[Intent]) -> (Vec3, Motion) {
    for &intent in intents {
        let player = PlayerId::LOCAL;
        app.world_mut().write_message(IntentOf { player, intent });
    }
    app.update();
    let (transform, motion, _) = body(app, PlayerId::LOCAL);
    (transform.translation, motion)
}

/// Returns the mean speed along a 30 degree slope of a body that walks `forward` (1 down it, -1
/// up it) for a second after half a second to get going, stepped `fps` times a second.
fn walked(fps: f64, forward: f32) -> f32 {
    let mut app = world(fps, Some(30.0));
    let z = if forward > 0.0 { 14.0 } else { -2.0 };
    put(&mut app, (Some(30.0), z), 0.05);
    let walk = [Intent::Move {
        forward,
        strafe: 0.0,
    }];
    let frames = |seconds: f64| (seconds * fps).round() as usize;
    (0..frames(0.5)).for_each(|_| _ = frame(&mut app, &walk));
    let from = frame(&mut app, &walk).0;
    let mut to = from;
    for _ in 0..frames(1.0) {
        let (at, motion) = frame(&mut app, &walk);
        assert!(motion.grounded, "left the slope at {at} at {fps} fps");
        to = at;
    }
    from.distance(to) * fps as f32 / frames(1.0) as f32
}

/// Walking up and down a 30 degree slope goes at the same speed at 30, 60 and 144 frames a
/// second, within two percent, and up it is slower than down it.
#[test]
fn a_slope_is_walked_at_the_same_speed_at_every_frame_rate() {
    for forward in [1.0, -1.0] {
        let speeds = [30.0, 60.0, 144.0].map(|fps| walked(fps, forward));
        let mean = speeds.iter().sum::<f32>() / 3.0;
        for speed in speeds {
            assert!(
                (speed - mean).abs() < 0.02 * mean,
                "{speeds:?} walking {forward}"
            );
        }
    }
    assert!(walked(60.0, -1.0) < walked(60.0, 1.0));
}

/// Dropped onto a 55 degree slope, the body slides down it on its feet: it never stands on it,
/// it is told sliding rather than falling, and it never slides faster than the cap.
#[test]
fn a_slope_too_steep_to_stand_on_slides() {
    let mut app = world(60.0, Some(55.0));
    put(&mut app, (Some(55.0), 4.0), 0.3);
    let mut slid = 0;
    for index in 0..60 {
        let (at, motion) = frame(&mut app, &[]);
        let high = slope(55.0, at.z) > FLAT + 0.5;
        let what = format!("frame {index}: at {at}, {motion:?}");
        assert!(!(high && motion.grounded), "{what}");
        assert!(motion.velocity.length() < SLIDE_CAP + 0.1, "{what}");
        slid += usize::from(high && motion.feet.sliding);
    }
    assert!(slid > 10, "slid {slid} frames");
}
