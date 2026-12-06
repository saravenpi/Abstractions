//! The bloom setting takes the glow on and off and leaves the camera HDR, so no material changes
//! its pipeline; the occlusion setting is left to the birth of the camera.

use bevy::camera::Hdr;
use bevy::pbr::ScreenSpaceAmbientOcclusion;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;

use super::configure_camera;
use crate::settings::Graphics;

/// Configures `camera` in `world` for `graphics` and applies the commands.
fn configured(world: &mut World, camera: Entity, graphics: &Graphics) {
    configure_camera(&mut world.commands(), camera, graphics);
    world.flush();
}

/// Bloom off keeps `Hdr` and drops only the glow; bloom on brings the glow back; neither adds
/// the occlusion pass, whatever its setting says.
#[test]
fn bloom_off_keeps_the_camera_hdr() {
    let mut world = World::new();
    let camera = world.spawn_empty().id();
    let mut graphics = Graphics {
        bloom: false,
        ambient_occlusion: true,
        ..default()
    };
    configured(&mut world, camera, &graphics);
    let has = |world: &World| {
        let at = world.entity(camera);
        (at.contains::<Hdr>(), at.contains::<Bloom>())
    };
    assert_eq!(has(&world), (true, false), "bloom off");
    graphics.bloom = true;
    configured(&mut world, camera, &graphics);
    assert_eq!(has(&world), (true, true), "bloom on");
    let occluded = world
        .entity(camera)
        .contains::<ScreenSpaceAmbientOcclusion>();
    assert!(!occluded, "occlusion is set only at birth");
}
