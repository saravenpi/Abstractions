//! Tests of what the place block carries besides the light: the sea glint follows its setting.

use bevy::prelude::*;

use super::PlaceUniform;
use super::track::glinting;

/// The sea glint setting reaches the sea: the w of the light at the camera, which the water shader
/// multiplies both glints by, is 1 with the glint on and 0 with it off, and the light itself stays.
#[test]
fn the_sea_glint_follows_its_setting() {
    let lit = PlaceUniform {
        eye_sun: Vec4::new(3.0, 2.0, 1.0, 0.0),
        ..default()
    };
    assert_eq!(glinting(lit, true).eye_sun, Vec4::new(3.0, 2.0, 1.0, 1.0));
    assert_eq!(glinting(lit, false).eye_sun, Vec4::new(3.0, 2.0, 1.0, 0.0));
}
