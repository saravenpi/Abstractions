//! Map tests: the Here group says where the player is and how far home and the ship are.

use bevy::math::DVec3;

use super::{Here, IN_SPACE, NOWHERE, said};
use crate::map::geo::coords;
use crate::universe::Universe;

/// The player reads their latitude and longitude on a planet and "In space" away from one. Home
/// reads its distance on the planet of the player, the name of its planet from another one,
/// and says so when it has no place.
#[test]
fn the_here_rows_say_where_things_are() {
    let universe = Universe::new(3);
    let home = universe.home();
    let radius = universe.planet(home).radius;
    let feet = Some((home, DVec3::X * radius));
    assert_eq!(said(Here::You, None, None, &universe), IN_SPACE);
    assert_eq!(said(Here::You, feet, feet, &universe), coords(DVec3::X));
    let base = Some((home, DVec3::X * radius + DVec3::Y * 340.0));
    assert_eq!(said(Here::Home, base, feet, &universe), "340 m");
    let name = universe.planet(home).name;
    assert_eq!(said(Here::Home, base, None, &universe), name);
    assert_eq!(said(Here::Ship, None, feet, &universe), NOWHERE);
}
