//! Tests of the sun shadows at dawn and dusk: the shadow maps switch with a band of hysteresis, and
//! the shaders grow the shadow in from nothing above the height where the maps come on, so neither
//! the switch nor a light hovering at the threshold shows a step.

use bevy::light::DirectionalLight;
use bevy::prelude::*;

use super::Aim;
use super::tune::{SHADOW_BAND, SHADOW_HEIGHT, SHADOW_KEEP, SHADOW_RISE};
use crate::render::smoothstep;

/// The shader that fades the shadow of the sun in.
const SHADER: &str = include_str!("../daylight.wesl");

/// Returns whether a light that `was` casting shadows casts them once aimed at `height` with `lux`
/// over a lux `floor`.
fn casts(was: bool, height: f32, lux: f32, floor: f32) -> bool {
    let aim = Aim {
        dir: Vec3::Y,
        height,
        color: Color::WHITE,
        lux,
        shadows: true,
        floor,
    };
    let mut light = DirectionalLight {
        shadow_maps_enabled: was,
        ..default()
    };
    aim.apply(
        (&mut Transform::default(), &mut GlobalTransform::default()),
        &mut light,
    );
    light.shadow_maps_enabled
}

/// A light comes on over the threshold and, once on, stays on through the band under it and down to
/// its share of the lux floor, and goes off past them.
#[test]
fn the_shadows_switch_with_a_band() {
    let inside = SHADOW_HEIGHT - 0.5 * SHADOW_BAND;
    assert!(!casts(false, inside, 1000.0, 0.0));
    assert!(casts(true, inside, 1000.0, 0.0));
    assert!(!casts(true, SHADOW_HEIGHT - 1.5 * SHADOW_BAND, 1000.0, 0.0));
    assert!(casts(false, SHADOW_HEIGHT * 1.5, 1000.0, 0.0));
    assert!(casts(true, 0.5, 90.0, 100.0) && !casts(false, 0.5, 90.0, 100.0));
    assert!(!casts(true, 0.5, 100.0 * SHADOW_KEEP * 0.9, 100.0));
}

/// Returns the numbers of the constant `name` of the shader, in the order they are written.
fn shader_constant(name: &str) -> Vec<f32> {
    let start = format!("const {name}:");
    let line = SHADER.lines().find(|line| line.starts_with(&start));
    let value = line.and_then(|line| line.split('=').nth(1)).unwrap_or("");
    let bare = value.replace("vec2<f32>", "");
    let numbers = bare.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'));
    numbers.filter_map(|number| number.parse().ok()).collect()
}

/// The shader gives the whole shadow of the sun back wherever the maps may be off, through the
/// band of hysteresis and up to the threshold, and grows it to whole over [`SHADOW_RISE`] above it,
/// so the maps switch where the shadow shows nothing.
#[test]
fn the_shadow_grows_in_after_the_maps_come_on() {
    let dawn = shader_constant("SHADOW_DAWN");
    assert_eq!(dawn.len(), 2);
    assert!((dawn[0] - SHADOW_HEIGHT).abs() < 1.0e-6);
    assert!((dawn[1] - (SHADOW_HEIGHT + SHADOW_RISE)).abs() < 1.0e-6);
    let given = |rise: f32| 1.0 - smoothstep(dawn[0], dawn[1], rise);
    assert_eq!(given(SHADOW_HEIGHT - SHADOW_BAND), 1.0);
    assert_eq!(given(SHADOW_HEIGHT), 1.0);
    assert!(given(SHADOW_HEIGHT + SHADOW_RISE) < 1.0e-4);
    let steps: Vec<f32> = (0..=60)
        .map(|k| given(SHADOW_HEIGHT + SHADOW_RISE * k as f32 / 60.0))
        .collect();
    assert!(
        steps
            .windows(2)
            .all(|pair| pair[1] <= pair[0] && pair[0] - pair[1] < 0.05)
    );
    assert!(
        SHADER.contains("out.fade = max(smoothstep(far * (1.0 - SHADOW_FADE), far, -z), dawn);")
    );
}
