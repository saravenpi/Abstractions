//! Tests of the eye under rock and of the dark: the camera opens one stop for each halving of the
//! sky's light that reaches it, never past its limit, so starlight and a cave with no lamp stay
//! black while the open sky keeps its own exposure.

use std::f32::consts::PI;

use bevy::camera::Exposure;

use super::field::shown;
use super::rock::sheltered;
use super::target_ev;
use super::tune::{DARKEST_EV, REFERENCE_LUX};
use crate::render::palette::Palette;
use crate::render::shelter::Shelter;

/// Luminance on the screen, in linear light, under which a picture reads black: a thousandth of
/// white.
const BLACK: f32 = 1.0e-3;

/// Lux of a clear moonless night on the Earth, starlight with airglow.
const STARLIGHT_LUX: f32 = 0.001;

/// In the open the camera keeps the exposure of the sky; half the sky's light opens it one stop,
/// and no light at all opens it only to its limit.
#[test]
fn the_eye_opens_for_the_dark_up_to_its_limit() {
    let sky = Exposure::EV100_BLENDER;
    assert_eq!(sheltered(sky, 1.0), sky);
    assert!((sheltered(sky, 0.5) - (sky - 1.0)).abs() < 1.0e-5);
    assert_eq!(sheltered(sky, 0.0), DARKEST_EV);
    assert_eq!(sheltered(sky, -3.0), DARKEST_EV);
    assert_eq!(sheltered(sky, 7.0), sky);
}

/// Whatever the light of the sky and however deep the camera, the exposure never opens past its
/// limit, so ground lit by starlight alone reads black.
#[test]
fn starlight_reads_black_at_every_exposure() {
    for lux in [0.0, STARLIGHT_LUX, 1.0, 300.0, REFERENCE_LUX] {
        for depth in [0.0, 3.0, 6.0, 10.0, 40.0] {
            let ev = sheltered(target_ev(lux), Shelter::of(depth));
            assert!(ev >= DARKEST_EV - 1.0e-5, "{ev} at {lux} lux, {depth} m");
            let seen = shown(STARLIGHT_LUX, ev);
            assert!(seen < BLACK * 1.0e-2, "{seen} at {lux} lux, {depth} m");
        }
    }
}

/// Deep in a cave at noon with no lamp, the ambient light the palette hands the scene is gone,
/// and the ground it lights reads black through the camera opened for the dark.
#[test]
fn a_cave_with_no_lamp_is_black() {
    let noon = Palette::at(0.25);
    let deep = Shelter::of(12.0);
    let ambient = noon.ambient_brightness * deep;
    let ev = sheltered(target_ev(REFERENCE_LUX), deep);
    assert_eq!(ev, DARKEST_EV);
    assert!(shown(PI * ambient, ev) < BLACK, "{ambient} cd/m2");
    let open = noon.ambient_brightness * Shelter::of(0.0);
    assert!(shown(PI * open, sheltered(target_ev(REFERENCE_LUX), 1.0)) > BLACK * 10.0);
}
