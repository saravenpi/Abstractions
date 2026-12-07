//! The crouch slide in the real controller: it starts from a sprint and not from a walk, sheds its
//! speed to friction and ends in a crouch, lasts longer down a slope, and a crouch on a slope too
//! steep for the friction slides down it from rest.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::stage::{app, body};
use crate::player::asks::gather;
use crate::player::controller::{Motion, drive};
use crate::player::{BODY_LENGTH, BODY_RADIUS, Player};
use crate::sim::{Intent, IntentOf, PlayerId};

/// Walks straight ahead.
const AHEAD: Intent = Intent::Move {
    forward: 1.0,
    strafe: 0.0,
};

/// Returns a world with the flat ground of the stage and, unless `slope` is zero, a plane
/// falling away ahead along -Z at `slope` degrees, with the body at rest on it 20 m up its back.
fn world(slope: f32) -> App {
    let mut app = app(&[(PlayerId::LOCAL, 0.0)]);
    app.add_systems(Update, (gather, drive).chain());
    if slope > 0.0 {
        let (sin, cos) = slope.to_radians().sin_cos();
        let turn = Quat::from_rotation_x(-slope.to_radians());
        app.world_mut().spawn((
            RigidBody::Static,
            Collider::cuboid(20.0, 1.0, 80.0),
            Transform::from_xyz(0.0, 30.0, 0.0).with_rotation(turn),
        ));
        let top = 30.0 + (0.5 + 20.0 * sin) / cos;
        put(
            &mut app,
            Vec3::new(0.0, top + BODY_LENGTH * 0.5 + BODY_RADIUS + 0.1, 20.0),
        );
    }
    frames(&mut app, 15, &[]);
    app
}

/// Puts the body at rest at render position `at`.
fn put(app: &mut App, at: Vec3) {
    let world = app.world_mut();
    let mut bodies = world.query_filtered::<(&mut Transform, &mut Motion), With<Player>>();
    for (mut transform, mut motion) in bodies.iter_mut(world) {
        transform.translation = at;
        *motion = Motion::default();
    }
}

/// Runs `count` frames with `asked` held and returns the motion of the body after each.
fn frames(app: &mut App, count: usize, asked: &[Intent]) -> Vec<Motion> {
    let mut seen = Vec::with_capacity(count);
    for _ in 0..count {
        for &intent in asked {
            let player = PlayerId::LOCAL;
            app.world_mut().write_message(IntentOf { player, intent });
        }
        app.update();
        seen.push(body(app, PlayerId::LOCAL).1);
    }
    seen
}

/// Returns how many frames a slide started from a sprint ahead in `app` lasts, the speed of each
/// of them, and the motion of the body after it.
fn slid(app: &mut App) -> (usize, Vec<f32>, Motion) {
    frames(app, 30, &[AHEAD, Intent::Boost]);
    let seen = frames(app, 120, &[AHEAD, Intent::Boost, Intent::Crouch]);
    let sliding: Vec<f32> = seen
        .iter()
        .take_while(|m| m.feet.slide)
        .map(|m| m.velocity.length())
        .collect();
    (sliding.len(), sliding, seen[seen.len() - 1])
}

/// Crouching at a walk crouches; crouching at a sprint slides at once, at least as fast as the
/// sprint, slows every frame after, and ends within two seconds in a full crouch at a crouch walk.
#[test]
fn a_slide_starts_from_a_sprint_and_wears_off() {
    let mut walking = world(0.0);
    frames(&mut walking, 30, &[AHEAD]);
    let crouched = frames(&mut walking, 30, &[AHEAD, Intent::Crouch]);
    assert!(crouched.iter().all(|m| !m.feet.slide), "a walk slid");
    let (count, speeds, after) = slid(&mut world(0.0));
    assert!(count > 15 && count < 60, "slid {count} frames");
    assert!(speeds[0] > 8.0, "{speeds:?}");
    assert!(speeds.windows(2).all(|w| w[1] < w[0]), "{speeds:?}");
    assert!(after.crouch == 1.0 && !after.feet.slide, "{after:?}");
    assert!(after.velocity.length() < 3.0, "{after:?}");
}

/// A slide down a 12 degree slope lasts at least half as long again as one on flat ground.
#[test]
fn a_slide_lasts_longer_downhill() {
    let (flat, _, _) = slid(&mut world(0.0));
    let (down, _, _) = slid(&mut world(12.0));
    assert!(
        down * 2 > flat * 3,
        "{down} frames downhill against {flat} on the flat"
    );
}

/// On a 36 degree slope the body stands still; crouched, it slides down it, faster and faster.
#[test]
fn a_crouch_on_a_steep_slope_slides_down() {
    let mut app = world(36.0);
    let standing = frames(&mut app, 30, &[]);
    assert!(standing[29].velocity.length() < 0.1, "{:?}", standing[29]);
    let seen = frames(&mut app, 30, &[Intent::Crouch]);
    let (early, last) = (seen[5], seen[29]);
    assert!(last.feet.slide, "{last:?}");
    assert!(last.velocity.z < -1.5, "{last:?}");
    let gained = last.velocity.length() - early.velocity.length();
    assert!(gained > 0.5, "gained {gained} m/s");
}
