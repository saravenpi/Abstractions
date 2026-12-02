//! The door of the habitat is opened by hand only: a robot that walks up to it, through the doorway
//! area and on into the hall never opens it.

use bevy::ecs::system::RunSystemOnce;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use crate::home::{Base, Door};
use crate::player::Player;
use crate::player::door::hold;
use crate::space::{Anchor, Frame};
use crate::universe::BodyId;

/// Middle of the doorway in the frame of the test base: the habitat stands 12 m west and 8 m south
/// of its centre with its floor level with it, and the door is 1.5 m right, 1.1 m up and 4.375 m out
/// of the middle of the habitat.
const DOORWAY: DVec3 = DVec3::new(-10.5, 1.1, 12.375);

/// Returns a world on the planet of a base at the centre of the test frame, its door shut.
fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Anchor {
        frame: Frame::Surface(BodyId::default()),
        origin: DVec3::ZERO,
        rotation: DQuat::IDENTITY,
        flat: false,
    });
    world.insert_resource(Base {
        body: BodyId::default(),
        centre: DVec3::ZERO,
        up: DVec3::Y,
        east: DVec3::X,
        north: DVec3::NEG_Z,
        wake: DVec3::new(-10.5, 0.0, 21.5),
        pad: DVec3::new(18.0, 0.0, -14.0),
        heading: DVec3::NEG_Z,
        door: DOORWAY,
    });
    world.init_resource::<Door>();
    world
}

/// A robot walks from the landing, 3.6 m in front of the door, through the doorway area and 3.4 m
/// into the hall. At every step the door stays asked shut and its motor stays at rest, though the
/// base saw the robot in the doorway on the way.
#[test]
fn walking_through_the_doorway_never_opens_the_door() {
    let mut world = world();
    let body = world.spawn((Player, Transform::default())).id();
    let mut seen = false;
    for step in 0..=70 {
        let z = DOORWAY.z + 3.6 - f64::from(step) * 0.1;
        let at = Vec3::new(DOORWAY.x as f32, 1.0, z as f32);
        world
            .entity_mut(body)
            .insert(Transform::from_translation(at));
        world.run_system_once(hold).expect("the door is watched");
        let mut door = world.resource_mut::<Door>();
        let phase = door.run(1.0 / 30.0);
        door.phase = phase;
        seen |= door.held;
        assert!(!door.open && door.phase == 0.0, "the door moved at {z}");
    }
    assert!(seen, "the robot never stood in the doorway");
}
