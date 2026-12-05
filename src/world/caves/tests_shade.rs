//! The shadows of the lights of a cave: the three nearest the camera hand their light to a twin with
//! shadows, the two together always give the light of one, and the twins go once the camera leaves.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

use super::lights::{CaveLight, pulse_cave_lights};
use super::shade::{Shadowed, Twin, choose, hand};
use super::tune::{SHADOW_FADE, SHADOWED};
use crate::render::GameCamera;

/// Seconds of one frame at 60 frames a second.
const FRAME: f32 = 1.0 / 60.0;

/// Metres from the camera of the lights of the test: the last stays out of reach and never casts
/// a shadow, so it shows the light of one.
const AT: [f32; 5] = [5.0, 10.0, 15.0, 20.0, 60.0];

/// Returns an app with a camera at the origin, the lights at [`AT`] along x, and the systems of the
/// shadows and the pulse, a frame at a time.
fn app() -> (App, Vec<Entity>) {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            FRAME,
        )))
        .add_systems(Update, (choose, hand, pulse_cave_lights).chain());
    app.world_mut()
        .spawn((GameCamera, GlobalTransform::IDENTITY));
    let lights = AT.map(|x| {
        let cave = CaveLight {
            base_intensity: 1000.0,
            phase: 0.0,
        };
        let light = PointLight {
            intensity: 1000.0,
            ..default()
        };
        let at = GlobalTransform::from_translation(Vec3::X * x);
        app.world_mut().spawn((cave, light, at)).id()
    });
    (app, lights.to_vec())
}

/// Returns the intensity of `light` and of its twin, if it has one.
fn given(app: &App, light: Entity) -> (f32, f32) {
    let world = app.world();
    let own = world.get::<PointLight>(light).unwrap().intensity;
    let twin = world
        .get::<Shadowed>(light)
        .and_then(|shadowed| shadowed.twin);
    let twin = twin
        .and_then(|twin| world.get::<PointLight>(twin))
        .map_or(0.0, |l| l.intensity);
    (own, twin)
}

/// The three nearest lights hand their light to a twin with shadows over the fade, the light and
/// its twin always giving together what a light without a twin gives, so no light pops.
#[test]
fn the_nearest_lights_fade_their_shadows_in() {
    let (mut app, lights) = app();
    let frames = (SHADOW_FADE / FRAME).ceil() as usize + 2;
    for _ in 0..frames {
        app.update();
        let one = given(&app, lights[4]).0;
        for light in &lights[..SHADOWED] {
            let (own, twin) = given(&app, *light);
            assert!(
                (own + twin - one).abs() < 1.0e-2 * one,
                "{own} + {twin} against {one}"
            );
        }
    }
    for (index, light) in lights.iter().enumerate() {
        let shadowed = app.world().get::<Shadowed>(*light);
        assert_eq!(shadowed.is_some(), index < SHADOWED, "light {index}");
    }
    let (own, twin) = given(&app, lights[0]);
    assert!(own < 1.0e-3 && twin > 0.0, "{own} {twin}");
    let mut twins = app.world_mut().query_filtered::<&PointLight, With<Twin>>();
    let casting: Vec<bool> = twins
        .iter(app.world())
        .map(|l| l.shadow_maps_enabled)
        .collect();
    assert_eq!(casting, vec![true; SHADOWED]);
}

/// Once the camera walks away, the twins hand the light back and go.
#[test]
fn the_twins_go_once_the_camera_leaves() {
    let (mut app, lights) = app();
    (0..60).for_each(|_| app.update());
    let mut camera = app
        .world_mut()
        .query_filtered::<&mut GlobalTransform, With<GameCamera>>();
    *camera.single_mut(app.world_mut()).unwrap() =
        GlobalTransform::from_translation(Vec3::Y * 500.0);
    (0..60).for_each(|_| app.update());
    let mut twins = app.world_mut().query_filtered::<(), With<Twin>>();
    assert_eq!(twins.iter(app.world()).count(), 0);
    assert!(
        lights
            .iter()
            .all(|light| app.world().get::<Shadowed>(*light).is_none())
    );
    assert!(given(&app, lights[0]).0 > 0.0);
}
