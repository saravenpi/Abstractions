//! Tests of the colours of the discs: a class has its own colour, a dark one is raised, and a
//! body that is not known has none.

use bevy::prelude::*;

use super::{FLOOR, lit, of, world};
use crate::computer::Target;
use crate::universe::{PlanetRecord, Universe};

/// Returns the strongest channel of `color` in linear light.
fn peak(color: Color) -> f32 {
    let linear = color.to_linear();
    linear.red.max(linear.green).max(linear.blue)
}

/// A dark colour is raised to the floor with its hue kept, a bright one is left alone, and
/// black becomes a grey.
#[test]
fn a_dark_disc_is_raised() {
    let dark = lit(Vec3::new(0.02, 0.01, 0.0)).to_linear();
    assert!((dark.red - FLOOR).abs() < 1e-5 && (dark.green - 0.5 * FLOOR).abs() < 1e-5);
    assert_eq!(dark.blue, 0.0);
    assert!((peak(lit(Vec3::new(0.2, 0.8, 0.4))) - 0.8).abs() < 1e-5);
    assert!((peak(lit(Vec3::ZERO)) - FLOOR).abs() < 1e-5);
}

/// Two classes do not share a colour, and every one is bright enough to read.
#[test]
fn a_class_has_its_own_colour() {
    let wet = world(&PlanetRecord::TEMPERATE);
    let dry = world(&PlanetRecord {
        ocean: 0.0,
        ..PlanetRecord::TEMPERATE
    });
    assert_ne!(wet, dry);
    assert!(peak(wet) >= FLOOR - 1e-5 && peak(dry) >= FLOOR - 1e-5);
}

/// A planet whose record is not known has no colour, a known one has, the home star has the
/// colour of its light, and no star has one without the universe.
#[test]
fn only_what_is_known_is_coloured() {
    let universe = Universe::new(3);
    let home = universe.planet(universe.home());
    let body = Target::Body(home.id);
    assert_eq!(of(body, None, Some(&universe)), None);
    assert_eq!(of(body, Some(&home), None), Some(world(&home.record)));
    let star = Target::Star(home.id.star);
    assert!(of(star, None, Some(&universe)).is_some());
    assert_eq!(of(star, None, None), None);
}
