//! Map tests: the zoom of the 3D view changes the level at the right distances and never
//! bounces between two levels.

use bevy::math::DVec3;

use super::{aimed, decide};
use crate::computer::Target;
use crate::map::nav::Place;
use crate::map::space::eye::Eye;
use crate::map::space::orbit::span;
use crate::map::space::rig::{body, system};
use crate::map::space::tune::{INSIDE, LAND};
use crate::universe::{StarId, Universe};

/// Past the edge of a level the view comes out to the level around it, close to a place it
/// goes into it, and between the two it stays.
#[test]
fn the_zoom_changes_the_level_at_its_edges() {
    let star = StarId::default();
    let here = Place::System(star);
    let planet = Place::Planet(body(1, 0));
    let near = Some((planet, LAND * 6.0e6));
    assert_eq!(
        decide(here, 9.0e13, near, Some(8.0e13)),
        Some(Place::Galaxy(star.galaxy))
    );
    assert_eq!(decide(here, 1.0e7, near, Some(8.0e13)), Some(planet));
    assert_eq!(decide(here, 1.0e9, near, Some(8.0e13)), None);
    assert_eq!(decide(here, 1.0e7, None, Some(8.0e13)), None);
    assert_eq!(decide(Place::Universe, 1.0e24, None, None), None);
}

/// The row looked at is the nearest to the focus when the camera is aimed at it, and never
/// the place the chart is already of.
#[test]
fn the_camera_aims_at_the_row_at_its_focus() {
    let lines = system();
    let here = Place::System(StarId::default());
    let on = |row: usize, dist: f64| Eye {
        focus: lines[row].at + DVec3::Z * 1.0e6,
        dist,
        ..Eye::default()
    };
    let found = aimed(&lines, &on(1, 1.0e8), here).unwrap();
    assert_eq!((found.0, found.1.target), (1, Target::Body(body(1, 0))));
    assert!(aimed(&lines, &on(1, 1.0e6), here).is_none());
    assert!(aimed(&lines, &on(0, 1.0e9), here).is_none());
}

/// The view goes into the home system and its galaxy from closer than it comes out of them,
/// and frames them from inside, so no level is left the moment it is entered or framed.
#[test]
fn no_level_bounces() {
    let universe = Universe::new(3);
    let star = universe.home().star;
    for place in [Place::System(star), Place::Galaxy(star.galaxy)] {
        let (enter, leave) = span(place, &universe).unwrap();
        assert!(enter > 0.0 && enter < INSIDE * leave, "{place:?}");
    }
    assert!(span(Place::Universe, &universe).is_none());
}
