//! Going in and out of the levels of the map. The map shows one level at a time: the galaxies,
//! the stars of a galaxy, a system or the surface of a world. Opening a place goes one level
//! into it, the tabs over the map jump to a level, and Back returns to the level before.

mod go;

pub use go::Nav;

use crate::computer::{Tab, Target};
use crate::map::level::Level;
use crate::universe::{BodyId, GalaxyId, StarId, Universe};

/// A level of the map, with the place it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The chart of the known galaxies.
    Universe,
    /// The chart of the known systems of a galaxy.
    Galaxy(GalaxyId),
    /// The chart of a star and its planets.
    System(StarId),
    /// The flat map of a planet or a moon.
    Planet(BodyId),
}

impl Place {
    /// Returns the level around this one, or nothing for the universe.
    pub fn parent(self) -> Option<Place> {
        match self {
            Place::Planet(body) => Some(Place::System(body.star)),
            Place::System(star) => Some(Place::Galaxy(star.galaxy)),
            Place::Galaxy(_) => Some(Place::Universe),
            Place::Universe => None,
        }
    }

    /// Returns the level that opening `target` goes into.
    pub fn of(target: Target) -> Place {
        match target {
            Target::Body(body) => Place::Planet(body),
            Target::Star(star) => Place::System(star),
            Target::Galaxy(galaxy) => Place::Galaxy(galaxy),
        }
    }

    /// Returns the level shown by `level` and a chart of `tab` on `inside`, where a chart
    /// with nothing inside shows the place of the ship, whose star is `ship`.
    pub fn shown(level: Level, (tab, inside): (Tab, Option<Target>), ship: StarId) -> Place {
        let star = match inside {
            Some(Target::Star(star)) => star,
            _ => ship,
        };
        match (level, tab, inside) {
            (Level::Planet(body), ..) => Place::Planet(body),
            (_, Tab::Universe, _) => Place::Universe,
            (_, Tab::Galaxy, Some(Target::Galaxy(galaxy))) => Place::Galaxy(galaxy),
            (_, Tab::Galaxy, _) => Place::Galaxy(star.galaxy),
            (_, Tab::System, _) => Place::System(star),
        }
    }

    /// Returns the levels from the universe down to this one.
    pub fn path(self) -> Vec<Place> {
        let mut path: Vec<Place> =
            std::iter::successors(Some(self), |place| place.parent()).collect();
        path.reverse();
        path
    }

    /// Returns the name of the level, as the path over the map writes it.
    pub fn name(self, universe: &Universe) -> String {
        match self {
            Place::Universe => "Universe".to_string(),
            Place::Galaxy(galaxy) => Target::Galaxy(galaxy).name(universe),
            Place::System(star) => Target::Star(star).name(universe),
            Place::Planet(body) => universe.planet(body).name,
        }
    }
}

#[cfg(test)]
#[path = "../nav_go_tests.rs"]
mod go_tests;
#[cfg(test)]
#[path = "../nav_tests.rs"]
mod tests;
