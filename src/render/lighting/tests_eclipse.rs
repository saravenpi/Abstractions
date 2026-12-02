//! Tests that an eclipse takes its share from the sun light of the scene.

use bevy::prelude::*;

use super::sun_light;
use crate::render::{Palette, PlaceUniform, SunDir};

/// An eclipse that leaves a share of the disc of the star leaves that share of the sun light
/// the place gives the camera, and a total one leaves none.
#[test]
fn the_sun_light_scales_with_an_eclipse() {
    let place = PlaceUniform {
        air: Vec4::new(60_000.0, 60.0, 1.0, 0.0),
        eye_sun: Vec4::new(11_400.0, 10_100.0, 8_300.0, 0.0),
        ..default()
    };
    let left = |lit: f32| SunDir {
        height: 0.6,
        lit,
        covered: 1.0 - lit,
        ..default()
    };
    let palette = Palette::at(0.3);
    let (_, full) = sun_light(&place, &left(1.0), &palette);
    let (_, lux) = sun_light(&place, &left(0.4), &palette);
    assert_eq!(full, 11_400.0);
    assert!((lux / full - 0.4).abs() < 1.0e-5, "{lux} of {full}");
    assert_eq!(sun_light(&place, &left(0.0), &palette).1, 0.0);
}
