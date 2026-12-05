//! The four levels of the map and the tabs that move between them: the surface of a world,
//! its system, the stars of its galaxy and the galaxies. The tabs are also the breadcrumb:
//! each names the place it shows.
//!
//! A level above the one shown comes from the place shown. A level under it comes from the
//! deepest place the player looked at on the way, or from where the player is, so that going
//! out to the stars and back in lands on the same world.

use crate::computer::Target;
use crate::map::nav::Place;

/// How many levels the map has.
pub const LEVELS: usize = 4;

/// What each level is called on its tab, from the surface out.
pub const TITLES: [&str; LEVELS] = ["Surface", "System", "Stars", "Galaxies"];

/// Returns the index of the level of `place`, from 0 for a surface to 3 for the galaxies.
pub fn index(place: Place) -> usize {
    match place {
        Place::Planet(_) => 0,
        Place::System(_) => 1,
        Place::Galaxy(_) => 2,
        Place::Universe => 3,
    }
}

/// Returns true when `inner` is `outer` or lies inside it.
pub fn inside(inner: Place, outer: Place) -> bool {
    inner.path().contains(&outer)
}

/// Returns the deepest place known under `place`: `deep`, the deepest place looked at, when it
/// lies inside `place`, else `place` itself; then `mine`, where the player is, when that lies
/// inside the place found. So a system that was only looked at as a chart still leads down
/// to the world the player stands on.
pub fn chain(place: Place, deep: Option<Place>, mine: Place) -> Place {
    let looked = deep.filter(|deep| inside(*deep, place)).unwrap_or(place);
    Some(mine)
        .filter(|mine| inside(*mine, looked))
        .unwrap_or(looked)
}

/// Returns the place each tab shows, from the surface out, or nothing for a level the chain
/// of `place` does not reach, such as the surface while no world was picked.
pub fn tabs(place: Place, deep: Option<Place>, mine: Place) -> [Option<Place>; LEVELS] {
    let mut shown = [None; LEVELS];
    for step in chain(place, deep, mine).path() {
        shown[index(step)] = Some(step);
    }
    shown
}

/// Returns the deepest place to remember once the map shows `to`: `deep` while `to` is on the
/// way to it, else `to`.
pub fn deepest(deep: Option<Place>, to: Place) -> Option<Place> {
    deep.filter(|deep| inside(*deep, to)).or(Some(to))
}

/// Returns the place `by` tabs away from the level at `at`, toward the galaxies when `by` is
/// positive, or nothing past either end and for a tab with no place.
pub fn step(tabs: &[Option<Place>; LEVELS], at: usize, by: isize) -> Option<Place> {
    let wanted = at as isize + by;
    let inside = (0..LEVELS as isize).contains(&wanted);
    inside.then(|| tabs[wanted as usize]).flatten()
}

/// Returns what stands for `place` in the rows of the level around it: a planet in its
/// system, a star among the stars and a galaxy among the galaxies.
pub fn target(place: Place) -> Option<Target> {
    match place {
        Place::Planet(body) => Some(Target::Body(body)),
        Place::System(star) => Some(Target::Star(star)),
        Place::Galaxy(galaxy) => Some(Target::Galaxy(galaxy)),
        Place::Universe => None,
    }
}

/// Returns the row the list of `place` opens on: the next place down the chain to `deep` or
/// to `mine`, so that coming out of a world selects that world.
pub fn seek(place: Place, deep: Option<Place>, mine: Place) -> Option<Target> {
    let path = chain(place, deep, mine).path();
    let below = path.get(LEVELS - index(place))?;
    target(*below)
}

#[cfg(test)]
#[path = "levels_tests.rs"]
mod tests;
