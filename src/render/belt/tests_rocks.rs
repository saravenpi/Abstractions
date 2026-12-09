//! Asteroid draw tests: the coarse mesh takes over at a distance that grows with the size of the
//! rock, and the colour of each kind stays within its albedo.

use super::material::tint;
use super::rocks::is_far;
use super::tune::LOD_ANGLE;
use crate::universe::AsteroidKind;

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
