//! A body under the height the planet gives with ground under it: on the floor of a cave or of a
//! dug hole it is where a body can be, and the rescue leaves it alone.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::lost::{stage, standing};
use super::stage::body;
use crate::player::Player;
use crate::player::lost::Rescues;
use crate::sim::{Intent, IntentOf, PlayerId};

/// Lays a fixed floor at `floor` metres, under the ground and closed over by it, lets its collider
/// settle, and stands the body on it.
fn cave(app: &mut App, floor: f32) {
    app.world_mut().spawn((
        RigidBody::Static,
        Collider::cuboid(60.0, 1.0, 60.0),
        Transform::from_xyz(0.0, floor - 0.5, 0.0),
    ));
    for _ in 0..3 {
        app.update();
    }
    let world = app.world_mut();
    let mut bodies = world.query_filtered::<&mut Transform, With<Player>>();
    for mut transform in bodies.iter_mut(world) {
        transform.translation = Vec3::Y * standing(floor);
    }
}

/// A body on the floor of a cave, 8 m under the height the planet gives, with the ground closed
/// over it, stays there for 120 frames: the floor under it is its ground, it is never rescued up
/// to the surface, and it still walks.
#[test]
fn a_body_on_a_cave_floor_stays_there() {
    let (mut app, height) = stage();
    let floor = height - 8.0;
    cave(&mut app, floor);
    let (player, forward) = (PlayerId::LOCAL, 1.0);
    let intent = Intent::Move {
        forward,
        strafe: 0.0,
    };
    for frame in 0..120 {
        if frame >= 90 {
            app.world_mut().write_message(IntentOf { player, intent });
        }
        app.update();
        let (transform, _, _) = body(&mut app, PlayerId::LOCAL);
        let at = transform.translation.y;
        assert!((at - standing(floor)).abs() < 0.2, "frame {frame}: {at}");
    }
    let (end, motion, _) = body(&mut app, PlayerId::LOCAL);
    assert!(motion.grounded, "{motion:?}");
    assert!(end.translation.with_y(0.0).length() > 1.0, "{end:?}");
    assert_eq!(app.world().resource::<Rescues>().count, 0);
}
