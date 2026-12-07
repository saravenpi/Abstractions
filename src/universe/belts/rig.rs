//! Belt test setups: systems with and without a giant, and every rock of a belt listed whole,
//! which only a test may do.

use super::super::giant_tests::{giant, systems};
use super::super::{SystemSpec, Universe};
use super::cell::Cell;
use super::lattice::Lattice;
use super::query::population;
use super::rock::{Asteroid, draw};
use super::{Belt, Family};

/// Returns a system whose innermost giant shapes a main belt: the home system of the first seed
/// that has one, else the first of the star sample.
pub fn shaped() -> SystemSpec {
    let home = |seed: u64| {
        let u = Universe::new(seed);
        u.system(u.home().star)
    };
    let homes = (1..6).map(home).find(|s| s.planets.iter().any(giant));
    homes.unwrap_or_else(|| {
        let mut all = systems().into_iter();
        all.find(|s| s.planets.iter().any(giant))
            .expect("the sample holds a giant")
    })
}

/// Returns a system with no giant planet, whose belt is cold.
pub fn plain() -> SystemSpec {
    let mut all = systems().into_iter();
    all.find(|s| !s.planets.iter().any(giant))
        .expect("the sample holds a system without a giant")
}

/// Returns the main swarm's rank in `belt`.
pub fn main_rank(belt: &Belt) -> usize {
    let rank = belt.swarms.iter().position(|s| s.family == Family::Main);
    rank.expect("a shaped system has a main belt")
}

/// Pushes every cell of `lattice` for one ring, eccentricity and inclination bin, named by
/// `base`, onto `out`.
fn angles(lattice: &Lattice, base: Cell, out: &mut Vec<Cell>) {
    for peri in 0..lattice.perihelia(base.ecc) {
        for node in 0..lattice.nodes(base.tilt) {
            for turn in 0..lattice.turns {
                out.push(Cell {
                    peri,
                    node,
                    turn,
                    ..base
                });
            }
        }
    }
}

/// Returns every cell of class `class` of every swarm of `belt`.
pub fn cells(belt: &Belt, class: u32) -> Vec<Cell> {
    let mut out = Vec::new();
    for (rank, swarm) in belt.swarms.iter().enumerate() {
        let lattice = &swarm.lattices[class as usize];
        let (eccs, tilts) = (lattice.eccs.0, lattice.tilts.0);
        for index in 0..lattice.rings * eccs * tilts {
            let base = Cell {
                swarm: rank as u32,
                class,
                ring: index / (eccs * tilts),
                ecc: index / tilts % eccs,
                tilt: index % tilts,
                peri: 0,
                node: 0,
                turn: 0,
            };
            angles(lattice, base, &mut out);
        }
    }
    out
}

/// Returns every rock of `belt` in the classes `classes`, by drawing every cell.
pub fn every(belt: &Belt, classes: std::ops::Range<u32>) -> Vec<Asteroid> {
    let all = classes.flat_map(|class| cells(belt, class));
    let rocks =
        |cell: Cell| (0..population(belt, &cell)).filter_map(move |slot| draw(belt, &cell, slot));
    all.flat_map(rocks).collect()
}
