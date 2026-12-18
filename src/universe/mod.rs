//! The universe as data: galaxies, stars and planets, each a pure function of one seed.
//!
//! Everything here is 64-bit and free of game systems. Distances are metres, times are seconds.

mod air;
pub mod belts;
mod class;
mod climate;
pub mod comets;
mod convection;
mod daystar;
mod density;
mod dust;
mod earthlike;
mod galaxy;
mod giant;
mod giant_look;
mod glow;
pub mod hash;
mod hill;
mod home;
mod ids;
mod kepler;
mod look;
mod moon;
mod names;
mod nudge;
mod orbit;
mod photosphere;
mod place;
mod planet;
mod record;
mod rings;
mod search;
mod sector;
mod shells;
mod spec;
mod spectrum;
mod spin;
mod star;
mod system;
mod units;
mod volatiles;
mod zone;

#[cfg(test)]
mod census_tests;
#[cfg(test)]
mod class_tests;
#[cfg(test)]
mod climate_tests;
#[cfg(test)]
mod daystar_tests;
#[cfg(test)]
mod earth_tests;
#[cfg(test)]
mod earthlike_tests;
#[cfg(test)]
mod giant_tests;
#[cfg(test)]
mod home_tests;
#[cfg(test)]
mod kepler_tests;
#[cfg(test)]
mod moon_tests;
#[cfg(test)]
mod range_moon_tests;
#[cfg(test)]
mod range_tests;
#[cfg(test)]
mod record_tests;
#[cfg(test)]
mod ring_tests;
#[cfg(test)]
mod scale_planet_tests;
#[cfg(test)]
mod scale_tests;
#[cfg(test)]
mod spectrum_order_tests;
#[cfg(test)]
mod spectrum_tests;
#[cfg(test)]
mod spin_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod volatiles_tests;

pub use air::{GAS_CONSTANT, Gas, Mix, NO_AIR, Part, TOP_SCALES, dense, heights, humidity};
pub use belts::{Asteroid, AsteroidId, AsteroidKind, Belt, Probe, Structure, Sweep};
pub use class::{MOLTEN, VOLCANIC};
pub use comets::Comet;
pub use convection::{Convection, SPOT_LIFE, SUPERGRANULE};
pub use daystar::{Daystar, solar_day, sun, turn};
pub use density::Parts;
pub use earthlike::{BREATH, HOME_RULE, PRESSURE, PULL, REACH, TEMPERATE};
pub use galaxy::{ARMS, CENTER_SPAN, RADIUS_LY};
pub use giant::{GIANT_MASS, GIANT_RADIUS};
pub use giant_look::{Giant, seed_shares};
pub use glow::Glow;
pub use hill::{CAPTURED_RADIUS, IMPACT_RADIUS, REGULAR_RADIUS};
pub use home::{COMFORT, LIT, MILD, SHORES, landable};
pub use ids::{BodyId, GalaxyId, StarId};
pub use kepler::Kepler;
pub use look::Look;
pub use photosphere::{centre, darkening, illuminance, limb, luminance, sun_illuminance};
pub use planet::{PLANET_RADIUS, ROCK, gravity, orbit_seconds};
pub use record::{PlanetClass, PlanetRecord, Water, Zone};
pub use rings::{RING_OUTER, ROCHE};
pub use sector::{SECTOR_STARS, sector_of};
pub use spec::{
    CARRY, GalaxyKind, GalaxySpec, Orbit, PlanetSpec, Rings, StarClass, StarSpec, SystemSpec,
};
pub use spectrum::{chroma, efficacy, tint};
pub use spin::breakup;
pub use system::{ORBIT, PLANETS, reach as system_reach};
pub use units::{
    AU, EARTH_MASS, EARTH_RADIUS, GRAVITATION, JUPITER_RADIUS, LY, PARSEC, SPEED_OF_LIGHT,
    STANDARD_GRAVITY, STARLIGHT, SUN_MASS, SUN_RADIUS, SUN_TEMPERATURE, YEAR,
};

use bevy::math::IVec3;
use bevy::prelude::Resource;

/// Width of one star sector in light-years: a cube that holds about 4 stars near the Sun.
pub const SECTOR_LY: f64 = 10.0;

/// Width of one star sector in metres.
pub const SECTOR_M: f64 = SECTOR_LY * LY;

/// Width in metres of the grid cells that each hold at most one galaxy: 3 million light-years,
/// the distance from the Milky Way to Andromeda, so neighbour galaxies lie 1.2 to 4.8 million
/// light-years apart.
pub const GALAXY_CELL: f64 = 3.0e6 * LY;

/// The whole universe, generated on demand from a seed.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Universe {
    seed: u64,
    home: BodyId,
    fitted: Option<nudge::Fitted>,
}

impl Universe {
    /// Builds the universe for a seed under the home rule of new worlds, [`HOME_RULE`]. The same
    /// seed always gives the same universe.
    ///
    /// This searches the neighbourhood of a Sun-like point of the home galaxy for the home
    /// planet, which takes a few milliseconds: keep the universe, do not build it again every
    /// frame. A saved world is built under its own rule, see [`Universe::under`].
    pub fn new(seed: u64) -> Self {
        Self::under(seed, HOME_RULE)
    }

    /// Returns the seed this universe was built from.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Returns the planet a new game starts on, always the same one for a seed: the nearest
    /// planet to a Sun-like point of the home galaxy, 0.52 radii out in the plane of the disc,
    /// that is solid, landable and homely: life with plants and herds on water, seas and land,
    /// a mean temperature between 0 and 35 C and a surface gravity of 0.7 to 1.3 standard. Under
    /// the Earth-like rule it also has 0.7 to 1.5 bar of nitrogen and oxygen, 5 to 30 C and 0.85
    /// to 1.05 standard gravities, see [`PRESSURE`]. It is found once, when the universe is built.
    pub fn home(&self) -> BodyId {
        self.home
    }

    /// Returns the galaxy of a grid cell, or nothing when the cell is empty.
    pub fn galaxy(&self, id: GalaxyId) -> Option<GalaxySpec> {
        galaxy::spec(self.seed, id)
    }

    /// Returns the galaxies whose cell lies within `cells` cells of `id` on every axis, `id` included.
    pub fn galaxies_near(&self, id: GalaxyId, cells: i32) -> Vec<GalaxySpec> {
        let n = 2 * cells.max(0) + 1;
        let offsets = (0..n * n * n).map(|i| IVec3::new(i % n, i / n % n, i / (n * n)) - cells);
        offsets
            .filter_map(|d| self.galaxy(GalaxyId(id.0 + d)))
            .collect()
    }

    /// Returns the stars of one sector of a galaxy, `stars[i].id.index == i`.
    pub fn stars_in_sector(&self, galaxy: GalaxyId, sector: IVec3) -> Vec<StarSpec> {
        let mut stars = Vec::new();
        if let Some(shape) = galaxy::shape(self.seed, galaxy) {
            sector::fill(&shape, galaxy, sector, &mut stars);
        }
        stars
    }

    /// Returns a star with its planets. A star that does not exist gives the home system.
    pub fn system(&self, id: StarId) -> SystemSpec {
        let star = self.star(id).or_else(|| self.star(self.home.star));
        let star = star.expect("the home galaxy always holds the home star");
        SystemSpec {
            planets: self.planets_of(&star),
            star,
        }
    }

    /// Returns one planet or moon. An index past the last planet gives the outermost one, and a
    /// moon that does not exist gives its planet.
    pub fn planet(&self, id: BodyId) -> PlanetSpec {
        let SystemSpec { star, mut planets } = self.system(id.star);
        let last = planets.len() - 1;
        let planet = planets.swap_remove(usize::from(id.index).min(last));
        moon::ranked(&star, &planet, id.moon).unwrap_or(planet)
    }
}
