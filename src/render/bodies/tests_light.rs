//! Light tests of the planet under the camera: its veil hands the light over from the ground to
//! the sky as the camera climbs, and every cloud shell is alpha-blended.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::Body;
use super::bake::cloudy;
use super::material::BodyMaterial;
use super::tests_app::{sky, system};
use crate::render::PlaceLight;
use crate::render::observer::Observer;
use crate::render::vantage::{Nearby, Vantage};
use crate::universe::PlanetSpec;

/// Returns the material of the giant planet, the camera `radii` radii above its centre.
fn planet_material(app: &mut App, near: &Nearby, giant: &PlanetSpec, radii: f64) -> BodyMaterial {
    let center = giant.position(0.0);
    let observer = Observer {
        eye: center + DVec3::Y * (giant.radius * radii),
        center,
        ..Observer::default()
    };
    app.insert_resource(Vantage::of(&observer, near, giant, Vec3::ZERO));
    app.update();
    app.update();
    let mut lit = app
        .world_mut()
        .query::<(&Body, &MeshMaterial3d<BodyMaterial>)>();
    let materials = app.world().resource::<Assets<BodyMaterial>>();
    let handle = lit
        .iter(app.world())
        .find(|(body, _)| **body == Body::Planet(giant.id))
        .expect("the planet is spawned")
        .1;
    materials
        .get(&handle.0)
        .expect("a body has its material")
        .clone()
}

/// Returns how many cloud shells are drawn, each one alpha-blended.
fn cloud_count(app: &mut App) -> usize {
    let mut clouds = app
        .world_mut()
        .query::<(&Body, &MeshMaterial3d<BodyMaterial>)>();
    let materials = app.world().resource::<Assets<BodyMaterial>>();
    clouds
        .iter(app.world())
        .filter(|(body, _)| matches!(**body, Body::Clouds(_)))
        .map(|(_, handle)| {
            let mat = materials.get(&handle.0).unwrap();
            assert!(mat.clouds);
            assert_eq!(mat.alpha_mode(), AlphaMode::Blend);
        })
        .count()
}

/// Within the reach of its veil the planet under the camera is lit by the light block of the ground,
/// blending smoothly across the handover-to-space band, while cloud shells are alpha-blended.
#[test]
fn the_planet_under_the_camera_takes_the_light_of_the_ground_near_it() {
    let (near, giant, _) = system();
    let mut app = sky(&near, &giant);
    let close = planet_material(&mut app, &near, &giant, 1.3);
    let ground = app.world().resource::<PlaceLight>().0;
    assert!(ground.air.z > 0.0, "{ground:?}");
    assert_eq!(close.place, ground);
    assert_eq!(close.body.veil.z, 1.0);
    let mid = planet_material(&mut app, &near, &giant, 1.75);
    assert!(
        mid.body.veil.z > 0.0 && mid.body.veil.z < 1.0,
        "{:?}",
        mid.body.veil
    );
    let far = planet_material(&mut app, &near, &giant, 2.1);
    assert_eq!(far.body.veil.z, 0.0);
    let count = cloud_count(&mut app);
    let expected = near.bodies().filter(|body| cloudy(body)).count();
    assert_eq!(count, expected);
}
