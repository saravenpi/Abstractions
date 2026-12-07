//! One orbital cell: its key, the rocks it holds on average, and how many it holds.

use super::lattice::Lattice;
use super::span::{Span, bin_span};
use super::swarm::{Swarm, rayleigh_share};

/// Most rocks of one cell: they fit the 6 bits of the slot.
pub const MOST_SLOTS: u32 = 63;

/// Bit offsets of the fields of a key, from the slot up: slot, mean longitude, node, periapsis,
/// inclination, eccentricity, ring, class and swarm.
const SHIFTS: [u32; 9] = [0, 6, 16, 26, 36, 42, 48, 56, 58];

/// Bit widths of the fields of a key, in the order of [`SHIFTS`].
const WIDTHS: [u32; 9] = [6, 10, 10, 10, 6, 6, 8, 2, 3];

/// One orbital cell: the bins its rocks lie in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cell {
    /// Rank of the swarm in its belt.
    pub swarm: u32,
    /// Rank of the size class.
    pub class: u32,
    /// Ring of semi-major axis.
    pub ring: u32,
    /// Eccentricity bin.
    pub ecc: u32,
    /// Inclination bin.
    pub tilt: u32,
    /// Bin of the longitude of the periapsis.
    pub peri: u32,
    /// Bin of the longitude of the ascending node.
    pub node: u32,
    /// Bin of the mean longitude at time 0.
    pub turn: u32,
}

impl Cell {
    /// Returns the key of rock `slot` of the cell: every field in its bits.
    pub fn key(&self, slot: u32) -> u64 {
        let fields = [
            slot, self.turn, self.node, self.peri, self.tilt, self.ecc, self.ring, self.class,
            self.swarm,
        ];
        let put = |(at, field): (usize, &u32)| u64::from(*field) << SHIFTS[at];
        fields
            .iter()
            .enumerate()
            .map(put)
            .fold(0, |key, bits| key | bits)
    }

    /// Returns the cell and the slot of a key.
    pub fn of(key: u64) -> (Self, u32) {
        let get = |at: usize| ((key >> SHIFTS[at]) & ((1 << WIDTHS[at]) - 1)) as u32;
        let cell = Self {
            swarm: get(8),
            class: get(7),
            ring: get(6),
            ecc: get(5),
            tilt: get(4),
            peri: get(3),
            node: get(2),
            turn: get(1),
        };
        (cell, get(0))
    }

    /// Returns the rocks the cell holds on average in `swarm`, whose lattice for its class is
    /// `lattice`: the swarm's rocks times the share of each bin.
    ///
    /// Semi-major axis follows the swarm's density, eccentricity and inclination their Rayleigh
    /// draws, the node is even, and the mean longitude and periapsis follow [`Swarm::crowd`].
    pub fn mean(&self, swarm: &Swarm, lattice: &Lattice) -> f64 {
        let axis = swarm.share(lattice.ring(self.ring));
        let ecc = rayleigh_share(swarm.scales.0, lattice.ecc(self.ecc));
        let tilt = rayleigh_share(swarm.scales.1, lattice.tilt(self.tilt));
        let turn = bin_span(self.turn, lattice.turns);
        let peri = bin_span(self.peri, lattice.perihelia(self.ecc));
        let middle = |span: Span| 0.5 * (span.lo + span.hi);
        let width = (turn.hi - turn.lo) * (peri.hi - peri.lo);
        let angles = swarm.crowd(middle(turn), middle(peri)) * width;
        lattice.rocks * axis * ecc * tilt * angles / f64::from(lattice.nodes(self.tilt))
    }
}

/// Returns a Poisson draw of mean `mean` from a uniform number `unit` from 0 to 1, by walking
/// the cumulative share, held to [`MOST_SLOTS`].
pub fn count(mean: f64, unit: f64) -> u32 {
    let mut chance = (-mean).exp();
    let mut total = chance;
    let mut found = 0;
    while unit > total && found < MOST_SLOTS {
        found += 1;
        chance *= mean / f64::from(found);
        total += chance;
    }
    found
}
