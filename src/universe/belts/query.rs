//! A query: every rock within reach of a point at a time, found cell by cell along the fiber.

use super::super::hash::Rng;
use super::Belt;
use super::cell::{Cell, count};
use super::fiber::{Arc, Lift, Probe, arcs, lifts};
use super::lattice::Lattice;
use super::rock::{Asteroid, draw};
use super::span::{Span, bin_span, bins};

/// The work space of belt queries, kept between them so that a query allocates nothing once
/// it has warmed up.
#[derive(Debug, Default, Clone)]
pub struct Sweep {
    /// Keys of the cells to visit.
    keys: Vec<u64>,
    /// Branches of the inclination bins of the lattice being swept.
    lifts: Vec<Lift>,
    /// The rocks the last query found within reach.
    pub found: Vec<Asteroid>,
    /// Cells the last query visited.
    pub cells: usize,
    /// Rocks the last query drew and measured.
    pub drawn: usize,
}

impl Sweep {
    /// Finds every rock of `belt` at least `smallest` metres wide within reach of `probe`.
    pub(super) fn run(&mut self, belt: &Belt, probe: &Probe, smallest: f64) {
        self.keys.clear();
        self.found.clear();
        for (rank, swarm) in belt.swarms.iter().enumerate() {
            for (class, lattice) in swarm.lattices.iter().enumerate() {
                if lattice.high > smallest {
                    let base = Cell {
                        swarm: rank as u32,
                        class: class as u32,
                        ring: 0,
                        ecc: 0,
                        tilt: 0,
                        peri: 0,
                        node: 0,
                        turn: 0,
                    };
                    self.lattice(belt.mu, probe, lattice, base);
                }
            }
        }
        self.keys.sort_unstable();
        self.keys.dedup();
        self.cells = self.keys.len();
        self.draw(belt, probe, smallest);
    }

    /// Gathers the cells of `lattice` along the fiber of `probe`, around a star of gravitational
    /// parameter `mu`. `base` names the swarm and the class.
    fn lattice(&mut self, mu: f64, probe: &Probe, lattice: &Lattice, base: Cell) {
        lifts(probe, lattice, &mut self.lifts);
        if self.lifts.is_empty() {
            return;
        }
        for ring in 0..lattice.rings {
            for ecc in 0..lattice.eccs.0 {
                let Some(found) = arcs(probe, lattice, mu, (ring, ecc)) else {
                    continue;
                };
                for arc in &found {
                    self.emit(probe, lattice, arc, Cell { ring, ..base });
                }
            }
        }
    }

    /// Gathers the cells of one branch of eccentric anomaly crossed with every branch of the
    /// inclination bins: their mean longitude, periapsis and node bins.
    ///
    /// The mean longitude now is the longitude less the equation of the centre and the turn of
    /// the tilted plane; at time 0 it was that less the drift. The periapsis is the mean
    /// longitude less the mean anomaly.
    fn emit(&mut self, probe: &Probe, lattice: &Lattice, arc: &Arc, base: Cell) {
        let peris = lattice.perihelia(arc.ecc);
        let along = Span {
            lo: probe.longitude - arc.centre.hi,
            hi: probe.longitude - arc.centre.lo,
        };
        for lift in &self.lifts {
            let nodes = lattice.nodes(lift.tilt);
            let start = along.widen(probe.reach + lift.reduction).minus(arc.drift);
            for turn in bins(start, lattice.turns) {
                let then = bin_span(turn, lattice.turns);
                let now = Span {
                    lo: then.lo + arc.drift.lo,
                    hi: then.hi + arc.drift.hi,
                };
                let cell = Cell {
                    ecc: arc.ecc,
                    tilt: lift.tilt,
                    turn,
                    ..base
                };
                corners(
                    &mut self.keys,
                    (peris, nodes),
                    now.minus(arc.mean),
                    lift.node,
                    cell,
                );
            }
        }
    }

    /// Draws the rocks of every gathered cell and keeps those at least `smallest` metres wide
    /// within reach of `probe`.
    fn draw(&mut self, belt: &Belt, probe: &Probe, smallest: f64) {
        self.drawn = 0;
        for &key in &self.keys {
            let (cell, _) = Cell::of(key);
            for slot in 0..population(belt, &cell) {
                self.drawn += 1;
                let Some(rock) = draw(belt, &cell, slot) else {
                    continue;
                };
                let near = rock.orbit.position(probe.time).distance(probe.at) <= probe.range;
                if near && rock.diameter >= smallest {
                    self.found.push(rock);
                }
            }
        }
    }
}

/// Pushes onto `keys` the cells like `cell` with every periapsis bin (of `counts.0`) the
/// periapsis span `peri` touches and every node bin (of `counts.1`) the node span `node` touches.
fn corners(keys: &mut Vec<u64>, counts: (u32, u32), peri: Span, node: Span, cell: Cell) {
    for peri in bins(peri, counts.0) {
        for node in bins(node, counts.1) {
            keys.push(Cell { peri, node, ..cell }.key(0));
        }
    }
}

/// Returns the rocks cell `cell` of `belt` holds: a Poisson draw of its mean from its own seed.
pub(super) fn population(belt: &Belt, cell: &Cell) -> u32 {
    let Some(swarm) = belt.swarms.get(cell.swarm as usize) else {
        return 0;
    };
    let Some(lattice) = swarm.lattices.get(cell.class as usize) else {
        return 0;
    };
    let mut rng = Rng::new(belt.seed_of(cell.key(0)) ^ COUNT_STREAM);
    count(cell.mean(swarm, lattice), rng.unit())
}

/// Bits mixed into a cell's seed for the draw of its rock count, so that it never shares a
/// stream with the cell's first rock.
const COUNT_STREAM: u64 = 0xC0FF_EE00_D15C_0001;
