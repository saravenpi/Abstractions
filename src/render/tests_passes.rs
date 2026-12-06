//! The game camera carries its passes for its whole life: the prepasses always, ambient occlusion
//! as the setting was at its birth. Nothing a change of the settings applies adds or removes one.
//!
//! Rewritten on purpose: the passes used to follow the height over the ground, the water and the
//! entry sheath, and every switch re-specialised every material and, on Metal, flashed stale
//! batches on screen.

use bevy::core_pipeline::prepass::{DepthPrepass, NormalPrepass};
use bevy::pbr::ScreenSpaceAmbientOcclusion;
use bevy::prelude::*;

use super::camera::give_passes;
use super::configure_camera;
use crate::settings::Graphics;

/// Returns which passes `camera` carries: ambient occlusion, depth prepass, normal prepass.
fn passes(world: &World, camera: Entity) -> (bool, bool, bool) {
    let at = world.entity(camera);
    (
        at.contains::<ScreenSpaceAmbientOcclusion>(),
        at.contains::<DepthPrepass>(),
        at.contains::<NormalPrepass>(),
    )
}

/// Returns a camera born in `world` with the occlusion setting `occlusion`.
fn born(world: &mut World, occlusion: bool) -> Entity {
    let camera = world.spawn_empty().id();
    let graphics = Graphics {
        ambient_occlusion: occlusion,
        ..default()
    };
    give_passes(&mut world.commands(), camera, &graphics);
    world.flush();
    camera
}

/// A camera born with the setting on or off carries both prepasses, and occlusion only with it on.
#[test]
fn a_camera_is_born_with_its_passes() {
    let mut world = World::new();
    let on = born(&mut world, true);
    let off = born(&mut world, false);
    assert_eq!(passes(&world, on), (true, true, true));
    assert_eq!(passes(&world, off), (false, true, true));
}

/// Every change of the graphics settings, occlusion and bloom flipped both ways, leaves the passes
/// of a live camera as they were at its birth.
#[test]
fn a_change_of_settings_leaves_the_passes_alone() {
    for at_birth in [true, false] {
        let mut world = World::new();
        let camera = born(&mut world, at_birth);
        let first = passes(&world, camera);
        for (occlusion, bloom) in [
            (true, true),
            (false, false),
            (!at_birth, true),
            (at_birth, false),
        ] {
            let graphics = Graphics {
                ambient_occlusion: occlusion,
                bloom,
                ..default()
            };
            configure_camera(&mut world.commands(), camera, &graphics);
            world.flush();
            assert_eq!(passes(&world, camera), first, "{occlusion} {bloom}");
        }
    }
}
