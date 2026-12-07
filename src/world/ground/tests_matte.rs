//! Tests that dry ground reads matte from any distance: the textured terrain lifts the roughness of its sets
//! over the matte floor, and the plain ground material and the ball of the planet stay over it.

use bevy::prelude::*;

use super::GroundMaterial;
use super::tune::MATTE;
use crate::world::props::PropAssets;

/// The shader that lays the ground materials on the terrain.
const LAYERS: &str = include_str!("layers.wesl");

/// The shader of the ball the planet turns into from afar.
const BODIES: &str = include_str!("../../render/bodies.wesl");

/// Returns the number the line of `shader` that starts with `start` gives a constant.
fn constant(shader: &str, start: &str) -> f32 {
    let line = shader.lines().find(|line| line.starts_with(start));
    let value = line.and_then(|line| line.split('=').nth(1)).unwrap_or("");
    value
        .trim()
        .trim_end_matches(';')
        .parse()
        .unwrap_or(f32::NAN)
}

/// Returns the roughness `matte` of `layers.wesl` gives ground of roughness `rough` with `soaked` of it wet.
fn matte(rough: f32, soaked: f32) -> f32 {
    let dry = 1.0 - soaked;
    rough + (MATTE + (1.0 - MATTE) * rough - rough) * dry
}

/// The textured terrain lifts every roughness a set can hold over the matte floor on dry ground, keeps the
/// order of its texels, and leaves the soaked foot of a beach its own sheen.
#[test]
fn dry_textured_ground_stays_matte() {
    assert_eq!(
        constant(LAYERS, "const GROUND_MATTE: f32 ="),
        MATTE,
        "layers.wesl and tune.rs disagree"
    );
    assert!(
        LAYERS.contains("return mix(rough, GROUND_MATTE + (1.0 - GROUND_MATTE) * rough, dry);")
    );
    assert!(LAYERS.contains(concat!(
        "out.material.perceptual_roughness = ",
        "matte(mix(input.material.perceptual_roughness, texel.rough, fade), strata);"
    )));
    let lifted: Vec<f32> = (0..=255u8)
        .map(|b| matte(f32::from(b) / 255.0, 0.0))
        .collect();
    assert!(
        lifted
            .iter()
            .all(|&rough| (MATTE..=1.0 + 1.0e-6).contains(&rough))
    );
    assert!(lifted.windows(2).all(|pair| pair[1] > pair[0]));
    assert_eq!(matte(0.5, 1.0), 0.5);
}

/// The plain ground material, which the terrain past the reach of the sets and every prop draw with, and
/// the ball of the planet are rough and reflect little.
#[test]
fn the_plain_ground_and_the_ball_are_matte() {
    let mut materials = Assets::<GroundMaterial>::default();
    let mut images = Assets::<Image>::default();
    let assets = PropAssets::new(&mut materials, &mut images);
    let base = &materials
        .get(&assets.material)
        .expect("the ground material")
        .base;
    assert!(base.perceptual_roughness >= MATTE);
    assert!(base.reflectance <= 0.05);
    assert!(constant(BODIES, "const ROUGHNESS: f32 =") >= MATTE);
    assert!(constant(BODIES, "const REFLECTANCE: f32 =") <= 0.05);
}
