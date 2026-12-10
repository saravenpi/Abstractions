//! Asteroid draw tests: the coarse mesh takes over at a distance that grows with the size of the
//! rock, the colour of each kind stays within its albedo, each rock has one of the shades, and a
//! faint speck too small to see is not drawn.

use super::cull::{fade, shown};
use super::material::{SHADES, shade, tint};
use super::rocks::is_far;
use super::tune::{DOT_ANGLE, FADE_BAND, FAINTEST, LOD_ANGLE};
use crate::universe::AsteroidKind;

#[test]
fn shades_are_in_range_and_vary() {
    let picks: Vec<usize> = (0..256u64).map(|k| shade(k * 0x9E37_79B9)).collect();
    assert!(picks.iter().all(|&s| s < SHADES.len()));
    assert_eq!(shade(42), shade(42));
    assert!((0..SHADES.len()).all(|s| picks.contains(&s)));
}

#[test]
fn a_dot_fades_in_over_the_last_magnitudes_before_the_limit() {
    assert_eq!(fade(FAINTEST), 0.0);
    assert_eq!(fade(FAINTEST + 3.0), 0.0);
    assert_eq!(fade(FAINTEST - FADE_BAND), 1.0);
    assert_eq!(fade(FAINTEST - 3.0), 1.0);
    assert!((fade(FAINTEST - 0.5 * FADE_BAND) - 0.5).abs() < 1.0e-9);
}

#[test]
fn faint_specks_are_not_drawn() {
    assert!(shown(DOT_ANGLE, false));
    assert!(shown(1.0e-6, true));
    assert!(!shown(1.0e-6, false));
}

#[test]
fn the_coarse_mesh_switch_grows_with_size() {
    let switch = |diameter: f64| 0.5 * diameter / LOD_ANGLE;
    let sizes = [2.0, 10.0, 100.0, 1000.0];
    for pair in sizes.windows(2) {
        assert!(switch(pair[0]) < switch(pair[1]));
    }
    for diameter in sizes {
        assert!(!is_far(diameter, 0.9 * switch(diameter)));
        assert!(is_far(diameter, 1.1 * switch(diameter)));
    }
}

#[test]
fn class_colours_stay_within_their_albedo() {
    for kind in [
        AsteroidKind::Carbon,
        AsteroidKind::Stony,
        AsteroidKind::Metal,
    ] {
        let colour = tint(kind);
        let albedo = kind.albedo() as f32;
        assert!(
            colour.min_element() > 0.0 && colour.max_element() <= albedo,
            "{kind:?}: {colour}"
        );
    }
}

#[test]
fn metal_is_reddish() {
    let colour = tint(AsteroidKind::Metal);
    assert!(colour.x > colour.y && colour.y > colour.z, "{colour}");
}
