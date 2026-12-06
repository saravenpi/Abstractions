//! One asteroid: its orbit, its size, what it is made of and how it holds together.

use std::f64::consts::{PI, TAU};

use super::super::hash::Rng;
use super::super::ids::StarId;
use super::super::kepler::{self, Kepler};
use super::super::units::GRAVITATION;
use super::cell::Cell;
use super::kind::{AsteroidKind, Structure, kind, structure};
use super::lattice::Lattice;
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
    /// The cell and the slot, packed: the bins of its orbital cell for a rock of the lattice, the
    /// place of its cell in space for a small rock.
    pub key: u64,
    /// 0 for a rock of the lattice, 1 km and up. For a small rock, see [`super::small`], the
    /// epoch it was drawn in plus 1.
    pub epoch: u32,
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

    /// Returns the pull of its gravity at its surface in metres per second squared, as a ball:
    /// `G M / R^2`. A 10 m rock pulls with a few millionths of a metre per second squared.
    pub fn surface_gravity(&self) -> f64 {
        GRAVITATION * self.mass() / (0.5 * self.diameter).powi(2)
    }

    /// Returns the speed in metres per second that leaves it for good from its surface:
    /// `sqrt(2 G M / R)`. Millimetres per second for a 10 m rock, metres per second at 3 km.
    pub fn escape_speed(&self) -> f64 {
        (2.0 * GRAVITATION * self.mass() / (0.5 * self.diameter)).sqrt()
    }
}

/// Returns a diameter in metres drawn from the size distribution between `low` and `high`, from
/// a uniform number `unit` from 0 to 1: `N(>D)` falls as `D` to the [`SLOPE`].
pub(super) fn diameter(low: f64, high: f64, unit: f64) -> f64 {
    let (a, b) = (low.powf(-SLOPE), high.powf(-SLOPE));
    (a - unit * (a - b)).powf(-1.0 / SLOPE)
}

/// Bits mixed into the seed of a cell's semi-major axis, so that it never shares a stream with
/// the cell's rocks or its count.
const AXIS_STREAM: u64 = 0xA815_0000_5EED_0002;

/// Returns the semi-major axis in metres every rock of cell `cell` shares: one per cell of its
/// ring, eccentricity, inclination, periapsis and node, whatever its mean longitude bin, drawn
/// evenly on a log scale across the ring.
///
/// Rocks sharing an axis share a mean motion, so the mean longitude a query looks for at any
/// time is known exactly from the cell, and the work of a query does not grow with time.
pub(super) fn axis(belt: &Belt, lattice: &Lattice, cell: &Cell) -> f64 {
    let ring = lattice.ring(cell.ring);
    let mut rng = Rng::new(belt.seed_of(Cell { turn: 0, ..*cell }.key(0)) ^ AXIS_STREAM);
    ring.lo * (ring.hi / ring.lo).powf(rng.unit())
}

/// Returns the orbit of a rock of cell `cell` drawn from `rng`, or nothing when its cell's axis
/// lies in a gap and the rock did not stay there. Each element is drawn inside its bin.
fn orbit(belt: &Belt, swarm: &Swarm, cell: &Cell, rng: &mut Rng) -> Option<Kepler> {
    let lattice = &swarm.lattices[cell.class as usize];
    let axis = axis(belt, lattice, cell);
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
            epoch: 0,
        },
        orbit,
        diameter,
        kind,
        structure: structure(diameter, kind),
    })
}
