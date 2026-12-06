//! Asteroid belts: where a system's rocks are, each a Kepler orbit drawn from the seed.
//!
//! A giant planet shapes the belt inside it: its resonances bound it, from the 4:1 to the 2:1,
//! and empty the Kirkwood gaps at the 3:1, 5:2 and 7:3. Its Trojans gather 60 degrees ahead of
//! and behind it, and its Hildas keep its 3:2 resonance. A system with no giant keeps a cold,
//! flat belt from its snow line out, cut only where its planets clear their orbits. Rocks are
//! stony inside the snow line and carbon-rich past it, with a few metal ones everywhere.
//!
//! No list of rocks exists. Every rock of 1 km and up lies in one orbital cell and is drawn from
//! the hash of its system, cell and slot, so a query finds the rocks near a point by visiting
//! the few cells whose orbits can pass there, see [`Sweep`]. Rocks from 10 m to 1 km are drawn
//! in cubes of space around the point instead, see [`small`]. The same seed and time give every caller the same
//! rocks, so players share them without a word on the network.

mod cell;
mod crowd;
mod fiber;
mod kind;
mod lattice;
pub mod makeup;
mod query;
mod rock;
mod shape;
mod small;
mod span;
mod state;
mod swarm;
pub mod tune;

#[cfg(test)]
mod rig;
#[cfg(test)]
mod tests_gaps;
#[cfg(test)]
mod tests_makeup;
#[cfg(test)]
mod tests_query;
#[cfg(test)]
mod tests_rock;
#[cfg(test)]
mod tests_small;

pub use fiber::Probe;
pub use kind::{AsteroidKind, Structure};
pub use query::Sweep;
pub use rock::{Asteroid, AsteroidId};
pub use span::Span;
pub use swarm::{Family, Swarm};

use super::Universe;
use super::hash::{self, Rng};
use super::ids::StarId;
use super::spec::SystemSpec;
use super::units::{AU, SUN_MASS};
use super::volatiles::FROST;
use cell::Cell;
use tune::{KM_ROCKS, ROCKS_SPREAD};

/// Child of the star seed the belt draws come from.
const BELT_STREAM: u64 = 0xBE17;

/// The small bodies of one system that orbit in belts.
#[derive(Debug, Clone, PartialEq)]
pub struct Belt {
    /// The star.
    pub star: StarId,
    /// Distance from the star in metres of the snow line, past which water ice stayed solid in
    /// the disc: `2.7 AU sqrt(L)` for a luminosity `L` in Suns.
    pub snow: f64,
    /// Its swarms: a main belt, Trojans and Hildas, or a cold belt.
    pub swarms: Vec<Swarm>,
    /// Gravitational parameter of the star in cubic metres per second squared.
    mu: f64,
    /// Seed every cell derives from.
    seed: u64,
}

impl Belt {
    /// Returns the belts of `system`.
    ///
    /// The count of rocks wider than 1 km is [`KM_ROCKS`] times the star mass in Suns, times a
    /// drawn factor up to [`ROCKS_SPREAD`] either way.
    pub fn of(system: &SystemSpec) -> Self {
        let star = &system.star;
        let seed = hash::child(star.seed, BELT_STREAM);
        let mut rng = Rng::new(seed);
        let rocks = KM_ROCKS * star.mass / SUN_MASS * ROCKS_SPREAD.powf(rng.range(-1.0, 1.0));
        let snow = AU * (star.luminosity / FROST).sqrt();
        Self {
            star: star.id,
            snow,
            swarms: shape::swarms(system, snow, rocks),
            mu: star.mu(),
            seed,
        }
    }

    /// Returns the seed of the cell and slot of key `key`.
    fn seed_of(&self, key: u64) -> u64 {
        hash::child(self.seed, key)
    }

    /// Finds every rock at least `smallest` metres wide within reach of `probe` and leaves them
    /// in `sweep.found`: rocks of 1 km and up from their orbital cells, the work growing with the
    /// rocks near the fiber of the point and not with the belt, and rocks down to 10 m from the
    /// cubes of space around it, within 200,000 km at most, see [`small`].
    pub fn near(&self, probe: &Probe, smallest: f64, sweep: &mut Sweep) {
        sweep.run(self, probe, smallest);
    }

    /// Returns the rock of `id`, or nothing when no rock of this belt has that identity. A small
    /// rock comes back at any time, whatever epoch lists rocks now.
    pub fn asteroid(&self, id: AsteroidId) -> Option<Asteroid> {
        if id.epoch > 0 {
            return small::rebuild(self, id);
        }
        let (cell, slot) = Cell::of(id.key);
        let held = id.star == self.star && slot < query::population(self, &cell);
        held.then(|| rock::draw(self, &cell, slot)).flatten()
    }
}

impl Universe {
    /// Returns the belts of the system of `star`, or of the home system when that star does not
    /// exist. Building the system costs some time: keep the belts while in the system.
    pub fn belt(&self, star: StarId) -> Belt {
        Belt::of(&self.system(star))
    }
}
