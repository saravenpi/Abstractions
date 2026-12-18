//! Tests of the shelter in the place block: a body deep in a cave is lit by the sky and the ground of
//! its place as dimly as the scene lights the rock around it, so the green of the grass over the cave
//! never shows on its shaded side.

use bevy::prelude::*;

use super::ambient::{BOUNCE_CAP, bounce, hemisphere, shift, with_ground};
use super::track::sheltered;
use super::{PlaceUniform, Sky};
use crate::render::Shelter;
use crate::render::air::Air;
use crate::render::moonlight::STARLIGHT;
use crate::render::palette::Palette;
use crate::render::scatter::luminance;

/// Linear colour of a grassy ground.
const GREEN: Vec3 = Vec3::new(0.1, 0.3, 0.12);

/// Returns the block of a camera at noon on a grassy planet that gets `share` of the open sky.
fn noon(share: f32) -> PlaceUniform {
    let sky = Sky::of(Vec3::ONE, &Air::HOME, (6000.0, 4000.0), STARLIGHT);
    let place = sky.uniform(Vec3::new(0.0, -6000.0, 0.0), Vec3::Y, (0.8, 0.0));
    sheltered(with_ground(place, GREEN), share)
}

/// Returns the ambient light a surface that leans `tilt` toward the sky gets at the camera under
/// `place`: what the scene gives, dimmed by the shelter, and the change of the shader.
fn ambient(place: &PlaceUniform, tilt: f32) -> (Vec3, Vec3) {
    let sky = place.eye_sky.truncate();
    let ground = bounce(GREEN, place.eye_sun.truncate(), 0.8, sky);
    let around = hemisphere(sky, ground, tilt);
    (sky * place.shelter.x + shift(place, around), around)
}

/// Deep in a cave, every side of a body gets the light of its place dimmed as the rock is: no
/// channel goes under zero, so the clamp of the shader leaves no green, and the bounce of the grass
/// gives no more than it gives the ground under the open sky, dimmed.
#[test]
fn a_body_deep_in_a_cave_takes_no_green_from_the_grass_above() {
    let share = Shelter::of(20.0);
    let place = noon(share);
    let rock = luminance(place.eye_sky.truncate() * share);
    for tilt in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        let (lit, around) = ambient(&place, tilt);
        assert!(lit.min_element() >= 0.0, "{tilt}: {lit}");
        assert!(
            (lit - around * share).abs().max_element() < 1.0e-3,
            "{tilt}: {lit}"
        );
        assert!(
            luminance(lit) <= BOUNCE_CAP * rock + 1.0e-3,
            "{tilt}: {lit}"
        );
    }
}

/// In the open the shelter changes nothing: the shader moves the ambient light of the camera to the
/// light of the place, as it always did.
#[test]
fn the_open_sky_moves_the_ambient_light_as_before() {
    let place = noon(1.0);
    let around = Vec3::new(300.0, 420.0, 610.0);
    assert_eq!(shift(&place, around), around - place.eye_sky.truncate());
    let sky = Sky::of(Vec3::ONE, &Air::HOME, (6000.0, 4000.0), STARLIGHT);
    assert_eq!(
        sky.uniform(Vec3::ZERO, Vec3::Y, (0.8, 0.0)).shelter,
        Vec4::new(1.0, Palette::SPACE_LUX, 0.0, 0.0)
    );
    assert_eq!(PlaceUniform::default().shelter, Vec4::ZERO);
}

/// The block carries the shelter in the x of its last field, keeps the light of the star in its y,
/// and leaves every other field alone.
#[test]
fn the_block_carries_the_shelter() {
    let place = noon(1.0);
    let deep = sheltered(place, 0.04);
    assert_eq!(deep.shelter, Vec4::new(0.04, Palette::SPACE_LUX, 0.0, 0.0));
    assert_eq!(deep.fields()[..9], place.fields()[..9]);
    assert_eq!(deep.fields()[9], deep.shelter);
}

/// The ground, the bodies, the animals and the grass dim the change of the ambient light by the
/// shelter of the block.
#[test]
fn the_shaders_dim_the_place_ambient_by_the_shelter() {
    let daylight = include_str!("../daylight.wesl");
    assert!(daylight.contains("* (sky_response(in) * place.shelter.x);"));
    let blades = include_str!("../../world/blades/blades.wesl");
    assert!(blades.contains("sky += (here.sky - place.eye_sky.rgb) * place.shelter.x;"));
}

/// The shader lights a place with the light of its own star, which the block carries in the y of its
/// shelter, and a star twice as far gives the camera a quarter of the direct light.
#[test]
fn a_place_is_lit_by_its_own_star() {
    let daylight = include_str!("../daylight.wesl");
    assert!(daylight.contains("let open = place.shelter.y * shadow_at(height, altitude, radius)"));
    assert!(
        daylight.contains("let lux = open + place.shelter.y * day.through * day.risen * left;")
    );
    assert!(daylight.contains("place.shelter.y / SPACE_LUX"));
    let sky = Sky::of(Vec3::ONE, &Air::HOME, (6000.0, 4000.0), STARLIGHT);
    let near = sky.uniform(Vec3::ZERO, Vec3::Y, (0.8, 9000.0));
    let dim = Sky {
        lux: Palette::SPACE_LUX / 4.0,
        ..sky
    };
    let far = dim.uniform(Vec3::ZERO, Vec3::Y, (0.8, 9000.0));
    assert_eq!(far.shelter.y, Palette::SPACE_LUX / 4.0);
    let sun_ratio = luminance(far.eye_sun.truncate()) / luminance(near.eye_sun.truncate());
    assert!((sun_ratio - 0.25).abs() < 1.0e-4, "{sun_ratio}");
    let day_near = sky
        .uniform(Vec3::ZERO, Vec3::Y, (0.8, 0.0))
        .eye_sky
        .truncate();
    let day_far = dim
        .uniform(Vec3::ZERO, Vec3::Y, (0.8, 0.0))
        .eye_sky
        .truncate();
    let sky_ratio = luminance(day_far) / luminance(day_near);
    assert!((sky_ratio - 0.25).abs() < 0.01, "{sky_ratio}");
    assert_eq!(
        dim.uniform(Vec3::ZERO, Vec3::Y, (-0.8, 0.0)).eye_sky,
        sky.uniform(Vec3::ZERO, Vec3::Y, (-0.8, 0.0)).eye_sky
    );
}
