//! Tests of the drops when the anchor leaves the surface frame: none stays drawn where it froze.

use bevy::prelude::*;

use super::drops::{Drop, Drops};
use super::leave;
use crate::space::{Anchor, Frame};

/// Returns an app whose anchor sits in the frame of a star system, holding `count` drops in flight.
fn aloft(count: usize) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).insert_resource(Anchor {
        frame: Frame::System(Default::default()),
        origin: Default::default(),
        rotation: Default::default(),
        flat: false,
    });
    let flying = Drop {
        velocity: Vec3::X * 20.0,
        up: Vec3::Y,
        level: 3.0,
        gravity: 9.81,
        life: 2.0,
        ..Drop::default()
    };
    let world = app.world_mut();
    let entities = (0..count)
        .map(|_| world.spawn((flying, Transform::from_scale(Vec3::ONE))).id())
        .collect();
    app.insert_resource(Drops {
        entities,
        awake: true,
        ..Drops::default()
    });
    leave(&mut app);
    app
}

/// The ship leaves the surface frame with spray in the air: on the next frame every drop is parked
/// and hidden, and the pool sleeps.
#[test]
fn drops_park_when_the_surface_frame_is_left() {
    let mut app = aloft(8);
    app.update();
    let world = app.world_mut();
    let mut drops = world.query::<(&Drop, &Transform)>();
    assert_eq!(drops.iter(world).count(), 8);
    for (drop, transform) in drops.iter(world) {
        assert_eq!(drop.life, 0.0);
        assert_eq!(transform.scale, Vec3::ZERO);
    }
    assert!(!world.resource::<Drops>().awake);
}
