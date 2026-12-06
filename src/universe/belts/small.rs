//! Small rocks, from [`SMALLEST`] to 1 km: drawn in cubes of space around a point, never listed.
//!
//! A belt holds 100,000 times more rocks over 10 m than over 1 km, since `N(>D)` grows as
//! `D^-2.5`. No lattice of orbital cells walks that many in time, so small rocks are drawn where
//! they are. At the start of each epoch of [`NEAR_EPOCH`] seconds, space is cut into cubes of
//! [`NEAR_CELL`] in the system frame. Each cube holds a Poisson count of the belt's density
//! there, see [`super::crowd`]. Each rock takes a place in its cube and the velocity of the
//! belt's flow plus a random part, and from them a Kepler orbit. The same seed, epoch and cube
//! give every caller the same rocks.
//!
//! A query lists the rocks of the current epoch: at the next epoch the cubes are drawn anew and
//! a rock nobody holds drops from the lists. A rock somebody works on is kept by its
//! [`AsteroidId`] and comes back whole from [`Belt::asteroid`] at any time, since its orbit is
//! real and lasts. A real belt is empty: about 3e-24 rocks over 10 m per cubic metre in the
//! middle of the Sun's belt, one in a ball of 43,000 km. A query a few thousand km wide around a
//! random place almost always finds nothing, as in the real belt.
//!
//! What mining and collecting read of a rock, all pure functions of the rock and the time: its
//! place in metres from the star at a time, `rock.orbit.position(time)`, half of
//! [`Asteroid::diameter`] for its radius, [`Asteroid::kind`], [`Asteroid::mass`],
//! [`Asteroid::surface_gravity`] and [`Asteroid::escape_speed`]. What it yields is its mass
//! shared by the table of its kind, `world::rocks::asteroid_yield`. Rocks near a point come from
//! [`Belt::near`], one rock from [`Belt::asteroid`].

use bevy::math::{DQuat, DVec3, IVec3};

use super::super::hash::{self, Rng};
use super::super::kepler;
use super::Belt;
use super::cell::count;
use super::crowd::{self, MOST_SWARMS, gauss, speed_bound};
use super::fiber::Probe;
use super::kind::{kind, structure};
use super::rock::{Asteroid, AsteroidId, diameter};
use super::state::orbit;
use super::tune::{CLASSES, NEAR_CELL, NEAR_EPOCH, NEAR_REACH, NEAR_SLACK, SMALLEST};

/// Bits mixed into the belt seed for the small rocks of an epoch.
const NEAR_STREAM: u64 = 0x5A11_0000_0000_0003;

/// Bits mixed into a cube's seed for the draw of its rock count.
const COUNT_STREAM: u64 = 0xC0FF_EE00_D15C_0004;

/// One cube of space in one epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cube {
    /// The epoch: universe time over [`NEAR_EPOCH`], rounded down.
    epoch: u32,
    /// Place of the cube: its lowest corner over [`NEAR_CELL`].
    at: IVec3,
}

impl Cube {
    /// Returns the key of rock `slot` of the cube: x in 20 bits, z in 20, y in 17, the slot in 6.
    fn key(self, slot: u32) -> u64 {
        let field =
            |v: i32, bits: u32| u64::from((v + (1 << (bits - 1))) as u32) & ((1 << bits) - 1);
        field(self.at.x, 20) << 43
            | field(self.at.z, 20) << 23
            | field(self.at.y, 17) << 6
            | u64::from(slot)
    }

    /// Returns the cube of epoch `epoch` and the slot a key names.
    fn of(epoch: u32, key: u64) -> (Self, u32) {
        let field =
            |shift: u32, bits: u32| ((key >> shift) & ((1 << bits) - 1)) as i32 - (1 << (bits - 1));
        let at = IVec3::new(field(43, 20), field(6, 17), field(23, 20));
        (Self { epoch, at }, (key & 63) as u32)
    }

    /// Returns the seed of the cube in `belt`.
    fn seed(self, belt: &Belt) -> u64 {
        let epoch = hash::child(belt.seed, NEAR_STREAM ^ u64::from(self.epoch));
        hash::cell(epoch, self.at)
    }
}

/// Returns how many rocks cube `cube` of `belt` holds, and the rocks each swarm holds there on
/// average, from the density at its centre at the start of its epoch.
fn population(belt: &Belt, cube: Cube) -> (u32, [f64; MOST_SWARMS]) {
    let mut weights = [0.0; MOST_SWARMS];
    let centre = (cube.at.as_dvec3() + 0.5) * NEAR_CELL;
    let start = f64::from(cube.epoch) * NEAR_EPOCH;
    let mean = crowd::cube(belt, centre, start, &mut weights);
    let mut rng = Rng::new(cube.seed(belt) ^ COUNT_STREAM);
    (count(mean, rng.unit()), weights)
}

/// Returns rock `slot` of cube `cube` of `belt`, whose swarms hold `weights` rocks there on
/// average: a swarm picked by its weight, a place in the cube, and the circular velocity there
/// jolted by the swarm's scales, radially by the eccentricity scale, along by half of it and up
/// by the inclination scale.
fn draw(belt: &Belt, cube: Cube, slot: u32, weights: &[f64; MOST_SWARMS]) -> Option<Asteroid> {
    let mut rng = Rng::new(hash::child(cube.seed(belt), u64::from(slot)));
    let mut pick = rng.unit() * weights.iter().sum::<f64>();
    let rank = weights.iter().position(|w| {
        pick -= w;
        pick < 0.0
    })?;
    let (e, i) = belt.swarms.get(rank)?.scales;
    let corner = cube.at.as_dvec3() * NEAR_CELL;
    let at = corner + DVec3::new(rng.unit(), rng.unit(), rng.unit()) * NEAR_CELL;
    let out = DVec3::new(at.x, 0.0, at.z).try_normalize()?;
    let ahead = DVec3::Y.cross(out);
    let jolt = out * e * gauss(&mut rng) + ahead * (1.0 + 0.5 * e * gauss(&mut rng));
    let velocity = (jolt + DVec3::Y * i * gauss(&mut rng)) * (belt.mu / at.length()).sqrt();
    let path = orbit(belt.mu, at, velocity, f64::from(cube.epoch) * NEAR_EPOCH);
    let width = diameter(SMALLEST, CLASSES[0], rng.unit());
    let made = kind(path.axis, belt.snow, &mut rng);
    let id = AsteroidId {
        star: belt.star,
        key: cube.key(slot),
        epoch: cube.epoch + 1,
    };
    Some(Asteroid {
        id,
        orbit: path,
        diameter: width,
        kind: made,
        structure: structure(width, made),
    })
}

/// Draws the rocks of cube `cube` of `belt` and pushes onto `found` those at least `smallest`
/// metres wide within `range` metres of the point of `probe`. Returns the rocks drawn.
fn visit(
    belt: &Belt,
    cube: Cube,
    probe: &Probe,
    (range, smallest): (f64, f64),
    found: &mut Vec<Asteroid>,
) -> usize {
    let (rocks, weights) = population(belt, cube);
    for slot in 0..rocks {
        let Some(rock) = draw(belt, cube, slot, &weights) else {
            continue;
        };
        let near = rock.orbit.position(probe.time).distance(probe.at) <= range;
        if near && rock.diameter >= smallest {
            found.push(rock);
        }
    }
    rocks as usize
}

/// Pushes onto `found` every small rock of `belt` at least `smallest` metres wide within reach
/// of `probe`, the reach held to [`NEAR_REACH`], and returns the rocks drawn.
///
/// The point is turned back to the start of the epoch with the circular flow at its distance,
/// and every cube within reach of it, grown by the most a rock strays from that flow since then,
/// is drawn.
pub(super) fn run(belt: &Belt, probe: &Probe, smallest: f64, found: &mut Vec<Asteroid>) -> usize {
    if smallest >= CLASSES[0] {
        return 0;
    }
    let range = probe.range.min(NEAR_REACH);
    let epoch = (probe.time / NEAR_EPOCH).floor().max(0.0);
    let lag = probe.time - epoch * NEAR_EPOCH;
    let r = probe.at.length().max(1.0);
    let spin = kepler::motion(belt.mu, r);
    let back = DQuat::from_rotation_y(-spin * lag) * probe.at;
    let search = NEAR_SLACK * (range + speed_bound(belt, r) * lag) * (1.0 + 2.0 * spin * lag);
    let (lo, hi) = (
        ((back - search) / NEAR_CELL).floor().as_ivec3(),
        ((back + search) / NEAR_CELL).floor().as_ivec3(),
    );
    let mut drawn = 0;
    for x in lo.x..=hi.x {
        for y in lo.y..=hi.y {
            for z in lo.z..=hi.z {
                let cube = Cube {
                    epoch: epoch as u32,
                    at: IVec3::new(x, y, z),
                };
                drawn += visit(belt, cube, probe, (range, smallest), found);
            }
        }
    }
    drawn
}

/// Returns the small rock of `id` in `belt`, or nothing when `id` names none.
pub(super) fn rebuild(belt: &Belt, id: AsteroidId) -> Option<Asteroid> {
    let (cube, slot) = Cube::of(id.epoch.checked_sub(1)?, id.key);
    let (rocks, weights) = population(belt, cube);
    let held = id.star == belt.star && slot < rocks;
    held.then(|| draw(belt, cube, slot, &weights)).flatten()
}
