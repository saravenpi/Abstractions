//! One asteroid: its orbit, its size, what it is made of and how it holds together.

use std::f64::consts::{PI, TAU};

use super::super::hash::Rng;
use super::super::ids::StarId;
use super::super::kepler::{self, Kepler};
use super::cell::Cell;
use super::kind::{AsteroidKind, Structure, kind, structure};
use super::span::{Span, bin_span};
use super::swarm::rayleigh_draw;
use super::tune::{LEAK, POROSITY, SLOPE};
use super::{Belt, Swarm};

/// Stable identity of one asteroid: its star and the key of its cell and slot. Mining and saves
/// keep it; the rock itself comes back from it, see [`Belt::asteroid`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AsteroidId {
    /// The star whose belt holds it.
    pub star: StarId,
    /// The bins of its cell and its slot, packed.
    pub key: u64,
}

/// One asteroid on its Kepler orbit around the star.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asteroid {
    /// Its identity.
    pub id: AsteroidId,
    /// Its orbit.
    pub orbit: Kepler,
    /// Its mean diameter in metres.
    pub diameter: f64,
    /// What it is made of.
    pub kind: AsteroidKind,
    /// How it holds together.
    pub structure: Structure,
}

impl Asteroid {
    /// Returns its bulk density in kilograms per cubic metre: the grain density less its voids.
    pub fn density(&self) -> f64 {
        let voids = match self.structure {
            Structure::Rubble => POROSITY.0,
            Structure::Monolith => POROSITY.1,
        };
        self.kind.grain() * (1.0 - voids)
    }

    /// Returns its mass in kilograms, as a ball of its diameter.
    pub fn mass(&self) -> f64 {
        PI / 6.0 * self.diameter.powi(3) * self.density()
    }
}

/// Returns a diameter in metres drawn from the size distribution between `low` and `high`, from
/// a uniform number `unit` from 0 to 1: `N(>D)` falls as `D` to the [`SLOPE`].
fn diameter(low: f64, high: f64, unit: f64) -> f64 {
    let (a, b) = (low.powf(-SLOPE), high.powf(-SLOPE));
    (a - unit * (a - b)).powf(-1.0 / SLOPE)
}

/// Returns the orbit of a rock of cell `cell` drawn from `rng`, or nothing when it fell in a gap
/// and did not stay there. Each element is drawn inside its bin.
fn orbit(belt: &Belt, swarm: &Swarm, cell: &Cell, rng: &mut Rng) -> Option<Kepler> {
    let lattice = &swarm.lattices[cell.class as usize];
    let ring = lattice.ring(cell.ring);
    let axis = ring.lo * (ring.hi / ring.lo).powf(rng.unit());
    if swarm.cleared(axis) && rng.unit() >= LEAK {
        return None;
    }
    let within = |span: Span, rng: &mut Rng| rng.range(span.lo, span.hi);
    let e = rayleigh_draw(swarm.scales.0, lattice.ecc(cell.ecc), rng.unit());
    let i = rayleigh_draw(swarm.scales.1, lattice.tilt(cell.tilt), rng.unit());
    let peri = within(bin_span(cell.peri, lattice.perihelia(cell.ecc)), rng);
    let node = within(bin_span(cell.node, lattice.nodes(cell.tilt)), rng);
    let along = within(bin_span(cell.turn, lattice.turns), rng);
    Some(Kepler {
        axis,
        eccentricity: e,
        inclination: i,
        node,
        periapsis: (peri - node).rem_euclid(TAU),
        anomaly: (along - peri).rem_euclid(TAU),
        motion: kepler::motion(belt.mu, axis),
    })
}

/// Returns rock `slot` of cell `cell` of `belt`, or nothing when the resonances emptied it.
///
/// Its draws come from the seed of the cell and the slot alone, so every caller gets the same
/// rock.
pub(super) fn draw(belt: &Belt, cell: &Cell, slot: u32) -> Option<Asteroid> {
    let swarm = belt.swarms.get(cell.swarm as usize)?;
    let lattice = swarm.lattices.get(cell.class as usize)?;
    let key = cell.key(slot);
    let mut rng = Rng::new(belt.seed_of(key));
    let orbit = orbit(belt, swarm, cell, &mut rng)?;
    let diameter = diameter(lattice.low, lattice.high, rng.unit());
    let kind = kind(orbit.axis, belt.snow, &mut rng);
    Some(Asteroid {
        id: AsteroidId {
            star: belt.star,
            key,
        },
        orbit,
        diameter,
        kind,
        structure: structure(diameter, kind),
    })
}
