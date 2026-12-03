//! Map tests: a place holds only what lies in it, and a marker of the 3D view is drawn only in
//! the view of the system, the galaxy or the universe it lies in.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{DVec3, IVec3};
use bevy::prelude::*;

use super::sight;
use crate::computer::{Target, target_position};
use crate::map::nav::Place;
use crate::map::space::eye::Eye;
use crate::map::space::orbit::Orbit;
use crate::universe::{GalaxyId, StarId, Universe, system_reach};

/// Returns the universe of the tests, its home star and a star near it.
fn stars() -> (Universe, StarId, StarId) {
    let universe = Universe::new(3);
    let star = universe.home().star;
    let spec = universe.star(star).unwrap();
    let near = universe.stars_near(star.galaxy, spec.pos, 30.0);
    let other = near.iter().find(|near| near.id != star).unwrap().id;
    (universe, star, other)
}

/// A point of the home system lies in it and in its galaxy, not in a system next to it nor
/// in another galaxy, and the universe holds it.
#[test]
fn a_place_holds_only_what_lies_in_it() {
    let (universe, star, other) = stars();
    let at = universe.star_position(star).unwrap();
    let reach = system_reach(&universe.star(star).unwrap());
    assert!(Place::System(star).holds(at, &universe));
    assert!(Place::System(star).holds(at + DVec3::X * 0.5 * reach, &universe));
    assert!(!Place::System(star).holds(at + DVec3::X * 2.0 * reach, &universe));
    assert!(!Place::System(other).holds(at, &universe));
    assert!(Place::Galaxy(star.galaxy).holds(at, &universe));
    let next = GalaxyId(star.galaxy.0 + IVec3::new(7, 0, 0));
    assert!(!Place::Galaxy(next).holds(at, &universe));
    assert!(Place::Universe.holds(at, &universe));
}

/// The ship over the home planet is drawn in the view of its system, its galaxy and the
/// universe, and in no view of the system next to it, even where the perspective would put
/// it on the map.
#[test]
fn a_marker_shows_only_in_the_view_of_its_place() {
    let (universe, star, other) = stars();
    let home = Target::Body(universe.home());
    let at = target_position(&universe, home, 0.0).unwrap();
    let eye = Eye {
        focus: universe.star_position(star).unwrap(),
        yaw: 0.0,
        pitch: FRAC_PI_2,
        dist: 1.0e12,
    };
    let seen = |eye: Eye, shown: Option<Place>| {
        let orbit = Orbit {
            eye,
            goal: eye,
            shown,
            ..default()
        };
        sight(&orbit, at, Some(&universe))
    };
    assert!(seen(eye, None).is_some());
    assert!(seen(eye, Some(Place::System(star))).is_some());
    assert!(seen(eye, Some(Place::Galaxy(star.galaxy))).is_some());
    assert!(seen(eye, Some(Place::Universe)).is_some());
    assert!(seen(eye, Some(Place::System(other))).is_none());
    let away = Eye {
        focus: universe.star_position(other).unwrap(),
        dist: 4.0 * universe.star_position(other).unwrap().distance(at),
        ..eye
    };
    assert!(seen(away, Some(Place::Galaxy(star.galaxy))).is_some());
    assert!(seen(away, Some(Place::System(other))).is_none());
}
