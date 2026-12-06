//! Tests that the sea is not drawn over dry land: the sea is one sheet at sea level under all the
//! ground, so a hole dug below sea level on land would show it unless the fragment shader drops the
//! sea wherever the floor map holds undug ground well above the sea.

use super::depth::{LAND, encode, wet};
use super::swell::{DRY_LAND, wet as drawn};

/// The shader source, to pin the rule mirrored here.
const SHADER: &str = include_str!("water.wesl");

/// Mirrors the share of the sea the shader keeps over a bed `depth` metres under the sea, signed
/// as the floor map stores it, where the map is known by `known`.
fn kept(depth: f32, known: f32) -> f32 {
    let dry = known * if -depth >= DRY_LAND { 1.0 } else { 0.0 };
    1.0 - dry
}

/// A hole dug on land above the sea shows no sea, a beach washed by waves and the open sea keep
/// it, and far out where the map is not known nothing is dropped.
#[test]
fn a_hole_dug_on_land_holds_no_sea() {
    assert_eq!(kept(-3.0, 1.0), 0.0, "land 3 m above the sea");
    assert_eq!(kept(-0.5, 1.0), 1.0, "a beach the waves wash");
    assert_eq!(kept(4.0, 1.0), 1.0, "the sea");
    assert_eq!(kept(-3.0, 0.0), 1.0, "past the floor map");
    const {
        assert!(
            DRY_LAND < LAND,
            "the floor map stores land high enough to tell it dry"
        )
    };
    assert!(!wet(&encode(-DRY_LAND, false)));
}

/// The shader holds the constant and folds the rule into the alpha of every fragment.
#[test]
fn the_shader_drops_the_sea_over_dry_land() {
    for line in [
        "const DRY_LAND: f32 = 1.0;",
        "let dry = bed.w * step(DRY_LAND, -bed.y);",
        "* (1.0 - dry);",
    ] {
        assert!(SHADER.contains(line), "the shader lost: {line}");
    }
}

/// The swell under the camera tells the sea drawn where the shader keeps it, so the underwater
/// view never fogs a camera in a hole dug on land below sea level.
#[test]
fn the_camera_is_wet_only_where_the_sea_is_drawn() {
    for depth in [-3.0, -1.0, -0.99, -0.5, 0.0, 4.0, 40.0] {
        assert_eq!(
            drawn(depth),
            kept(depth, 1.0) > 0.0,
            "bed {depth} m under the sea"
        );
    }
}
