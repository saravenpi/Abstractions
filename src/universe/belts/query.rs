//! A query: every rock within reach of a point at a time, found cell by cell along the fiber.

use super::super::hash::Rng;
use super::super::kepler;
use super::Belt;
use super::cell::{Cell, count};
use super::fiber::{Arc, Lift, Probe, arcs, lifts};
use super::lattice::Lattice;
use super::rock::{Asteroid, axis, draw};
use super::small;
use super::span::{Span, bins};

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

/// What the walk of one lattice reads: the belt, the lattice and the probe.
#[derive(Clone, Copy)]
struct Walk<'a> {
    /// The belt walked.
    belt: &'a Belt,
    /// The lattice of the swarm and class walked.
    lattice: &'a Lattice,
    /// What the query asks.
    probe: &'a Probe,
}

/// The angles in radians a rock along one branch of its orbit can have now: its mean longitude,
/// and the longitudes of its periapsis and of its node.
#[derive(Clone, Copy)]
struct Fan {
    /// Mean longitudes now.
    now: Span,
    /// Longitudes of the periapsis.
    peri: Span,
    /// Longitudes of the ascending node.
    node: Span,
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
                    let walk = Walk {
                        belt,
                        lattice,
                        probe,
                    };
                    self.lattice(walk, base);
                }
            }
        }
        self.keys.sort_unstable();
        self.keys.dedup();
        self.cells = self.keys.len();
        self.draw(belt, probe, smallest);
        self.drawn += small::run(belt, probe, smallest, &mut self.found);
    }

    /// Gathers the cells of the lattice of `walk` along the fiber of its probe. `base` names the
    /// swarm and the class.
    fn lattice(&mut self, walk: Walk, base: Cell) {
        lifts(walk.probe, walk.lattice, &mut self.lifts);
        if self.lifts.is_empty() {
            return;
        }
        for ring in 0..walk.lattice.rings {
            for ecc in 0..walk.lattice.eccs.0 {
                let Some(found) = arcs(walk.probe, walk.lattice, (ring, ecc)) else {
                    continue;
                };
                for arc in &found {
                    self.emit(walk, arc, Cell { ring, ..base });
                }
            }
        }
    }

    /// Gathers the cells of one branch of eccentric anomaly crossed with every branch of the
    /// inclination bins.
    ///
    /// The mean longitude now is the longitude less the equation of the centre and the turn of
    /// the tilted plane, and the periapsis is the mean longitude less the mean anomaly.
    fn emit(&mut self, walk: Walk, arc: &Arc, base: Cell) {
        let longitude = walk.probe.longitude;
        let along = Span {
            lo: longitude - arc.centre.hi,
            hi: longitude - arc.centre.lo,
        };
        for lift in &self.lifts {
            let now = along.widen(walk.probe.reach + lift.reduction);
            let fan = Fan {
                now,
                peri: now.minus(arc.mean),
                node: lift.node,
            };
            let cell = Cell {
                ecc: arc.ecc,
                tilt: lift.tilt,
                ..base
            };
            corners(&mut self.keys, walk, fan, cell);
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

/// Pushes onto `keys` the cells like `cell` of every periapsis and node bin `fan` touches, each
/// with the bins of mean longitude at time 0 its rocks can have: the mean longitude now less the
/// mean motion of the cell's axis times the time, see [`axis`].
fn corners(keys: &mut Vec<u64>, walk: Walk, fan: Fan, cell: Cell) {
    let lattice = walk.lattice;
    for peri in bins(fan.peri, lattice.perihelia(cell.ecc)) {
        for node in bins(fan.node, lattice.nodes(cell.tilt)) {
            let cell = Cell { peri, node, ..cell };
            let shared = axis(walk.belt, lattice, &cell);
            let drift = kepler::motion(walk.belt.mu, shared) * walk.probe.time;
            for turn in bins(fan.now.shift(-drift), lattice.turns) {
                keys.push(Cell { turn, ..cell }.key(0));
            }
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
