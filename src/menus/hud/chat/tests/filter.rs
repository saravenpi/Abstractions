//! The /filter command of a development build, run on a bare world: it sets the neutral density
//! filter in front of the camera that shows the surface of a star.

use bevy::prelude::*;

use super::super::commands::run;
use crate::render::Filter;

/// /filter sets the density of the filter, takes it away with no number, and refuses a word or a
/// density out of range.
#[test]
fn filter_sets_the_density() {
    let mut world = World::new();
    assert_eq!(run(&mut world, "filter 5").unwrap(), "Filter of density 5.");
    assert_eq!(world.resource::<Filter>().density, 5.0);
    run(&mut world, "filter").unwrap();
    assert_eq!(world.resource::<Filter>().density, 0.0);
    assert!(run(&mut world, "filter dark").is_err());
    assert!(run(&mut world, "filter 40").is_err());
    assert!((Filter { density: 1.0 }.stops() - 10.0_f32.log2()).abs() < 1.0e-6);
}
