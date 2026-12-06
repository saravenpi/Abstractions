//! Tests of the exposure of the mirror camera: it follows the metered exposure of the game camera.

use bevy::camera::Exposure;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::MirrorCamera;
use super::expose::expose;
use crate::render::Metered;

/// The mirror camera, spawned at the reference exposure, takes the exposure the game camera is
/// metered to, so the actors in the water are as bright as on land.
#[test]
fn the_mirror_takes_the_metered_exposure() {
    let mut world = World::new();
    let ev = Exposure::EV100_BLENDER - 0.7;
    world.insert_resource(Metered { ev });
    let mirror = MirrorCamera {
        target: Handle::default(),
        blank: Handle::default(),
    };
    let camera = world.spawn((mirror, Exposure::default())).id();
    world.run_system_once(expose).expect("the exposure runs");
    assert_eq!(world.get::<Exposure>(camera).map(|own| own.ev100), Some(ev));
}
