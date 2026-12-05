//! Tests of the levels of the map: what each tab shows, where the arrows go, and which row a
//! level opens on.

use super::{chain, deepest, index, seek, step, tabs};
use crate::computer::Target;
use crate::map::nav::Place;
use crate::universe::{BodyId, Universe};

/// Returns the home planet and a planet of another system of the same galaxy.
fn worlds() -> (BodyId, BodyId) {
    let home = Universe::new(3).home();
    let mut far = home;
    far.star.index += 1;
    (home, far)
}

/// On a surface every tab has a place: the world, its system, its galaxy and the galaxies.
#[test]
fn a_surface_fills_every_tab() {
    let (home, _) = worlds();
    let shown = tabs(Place::Planet(home), None, Place::Planet(home));
    assert_eq!(shown[0], Some(Place::Planet(home)));
    assert_eq!(shown[1], Some(Place::System(home.star)));
    assert_eq!(shown[2], Some(Place::Galaxy(home.star.galaxy)));
    assert_eq!(shown[3], Some(Place::Universe));
}

/// Out at the galaxies the tabs under them lead back to where the player is.
#[test]
fn the_tabs_lead_back_to_the_player() {
    let (home, _) = worlds();
    let shown = tabs(Place::Universe, None, Place::Planet(home));
    assert_eq!(shown[0], Some(Place::Planet(home)));
    assert_eq!(index(shown[1].unwrap()), 1);
}

/// The deepest place looked at wins over the place of the player, and a system the player
/// is not in has no surface tab until a world of it is opened.
#[test]
fn the_deepest_place_looked_at_is_kept() {
    let (home, far) = worlds();
    let mine = Place::Planet(home);
    let shown = tabs(Place::System(far.star), None, mine);
    assert_eq!(shown[0], None);
    assert_eq!(shown[1], Some(Place::System(far.star)));
    let deep = deepest(None, Place::Planet(far));
    assert_eq!(deepest(deep, Place::System(far.star)), deep);
    let galaxy = Place::Galaxy(far.star.galaxy);
    assert_eq!(chain(galaxy, deep, mine), Place::Planet(far));
    let home_system = Place::System(home.star);
    assert_eq!(deepest(deep, home_system), Some(home_system));
}

/// The arrows walk the tabs and stop at both ends and at a tab with no place.
#[test]
fn the_arrows_walk_the_tabs() {
    let (home, far) = worlds();
    let full = tabs(Place::Planet(home), None, Place::Planet(home));
    assert_eq!(step(&full, 0, 1), Some(Place::System(home.star)));
    assert_eq!(step(&full, 3, 1), None);
    assert_eq!(step(&full, 0, -1), None);
    let bare = tabs(Place::System(far.star), None, Place::Planet(home));
    assert_eq!(step(&bare, 1, -1), None);
}

/// A level opens on the place the player came out of, or on where they are.
#[test]
fn a_level_opens_on_the_place_below() {
    let (home, far) = worlds();
    let mine = Place::Planet(home);
    let system = Place::System(home.star);
    assert_eq!(seek(system, None, mine), Some(Target::Body(home)));
    let galaxy = Target::Galaxy(home.star.galaxy);
    assert_eq!(seek(Place::Universe, None, mine), Some(galaxy));
    assert_eq!(seek(Place::Planet(home), None, mine), None);
    let deep = Some(Place::Planet(far));
    let stars = Place::Galaxy(far.star.galaxy);
    assert_eq!(seek(stars, deep, mine), Some(Target::Star(far.star)));
    assert_eq!(seek(Place::System(far.star), None, mine), None);
}

/// A chart that was looked at is itself the deepest place looked at. Its surface tab still
/// leads to the world the player stands on, as it does before any chart was looked at.
#[test]
fn a_chart_looked_at_still_leads_to_the_player() {
    let (home, far) = worlds();
    let mine = Place::Planet(home);
    let system = Place::System(home.star);
    let shown = tabs(system, deepest(None, system), mine);
    assert_eq!(shown[0], Some(mine));
    assert_eq!(seek(system, Some(system), mine), Some(Target::Body(home)));
    let other = Place::System(far.star);
    assert_eq!(tabs(other, Some(other), mine)[0], None);
}
