//! The cells small life is rolled in: a lattice of [`CELL`]-metre cubes in the frame of the planet,
//! each owning the point of the sea-level sphere under its centre when that point falls inside it.
//! A cell's seed comes from the planet's, so every player rolls the same groups at the same places.

use bevy::math::{DVec3, IVec3};

use super::habit::Habit;
use super::tune::{CELL, FILL, GROUPS};
use crate::universe::hash::{Rng, cell, child};

/// Salt of the cells of small life, apart from the other uses of the planet seed.
const SALT: u64 = 0x0B06_5EED;

/// A group that should be drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Want {
    /// Identity of the group, never 0: the seed of its cell, or of its carcass.
    pub key: u64,
    /// What it does.
    pub habit: Habit,
    /// Unit direction of its home in the frame of the planet.
    pub dir: DVec3,
    /// Metres from the camera.
    pub metres: f32,
}

/// One slot of the pool as the census deals it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Slot {
    /// Identity of its group, 0 when free.
    pub key: u64,
    /// True while its group fades out.
    pub leaving: bool,
}

/// Returns the cell of the lattice holding the point `radius` metres out along unit direction `dir`.
pub fn cell_of(dir: DVec3, radius: f64) -> IVec3 {
    (dir * radius / CELL).floor().as_ivec3()
}

/// Returns the unit direction of the point of the sphere of `radius` metres that cell `at` owns,
/// or nothing when the point under its centre falls in another cell.
fn owned(at: IVec3, radius: f64) -> Option<DVec3> {
    let dir = ((at.as_dvec3() + 0.5) * CELL).normalize_or_zero();
    (dir != DVec3::ZERO && cell_of(dir, radius) == at).then_some(dir)
}

/// Returns the group of the cell of `seed`: present when its first roll falls under [`FILL`] times
/// the summed `shares` of the habits, in the order of [`Habit::ALL`], times `level`, the setting;
/// the habit by its second roll, as likely as its share; and its home by three more inside the cell
/// `at`, pushed onto the sphere. A lower level keeps a subset of the groups of a higher one.
fn pick(seed: u64, at: IVec3, shares: &[f32; 7], level: f32) -> Option<Want> {
    let mut rng = Rng::new(seed);
    let total: f32 = shares.iter().sum();
    if rng.unit() as f32 >= FILL * total.min(1.0) * level {
        return None;
    }
    let mut left = rng.unit() as f32 * total;
    let habit = Habit::ALL
        .into_iter()
        .zip(shares)
        .find(|(_, share)| {
            left -= **share;
            left < 0.0
        })
        .map_or(Habit::Crawl, |(habit, _)| habit);
    let inside = DVec3::new(
        rng.range(0.15, 0.85),
        rng.range(0.15, 0.85),
        rng.range(0.15, 0.85),
    );
    let dir = ((at.as_dvec3() + inside) * CELL).normalize();
    Some(Want {
        key: seed,
        habit,
        dir,
        metres: 0.0,
    })
}

/// Fills `out` with the groups of the cells within `range` metres of unit direction `eye` on the
/// planet of seed `planet` and sea-level `radius`, rolled from `shares` at `level`, nearest first.
pub fn around(
    planet: u64,
    (eye, radius): (DVec3, f64),
    (shares, level): (&[f32; 7], f32),
    range: f32,
    out: &mut Vec<Want>,
) {
    out.clear();
    let centre = cell_of(eye, radius);
    let n = (f64::from(range) / CELL).ceil() as i32 + 1;
    let side = 2 * n + 1;
    let salt = child(planet, SALT);
    for i in 0..side * side * side {
        let at = centre + IVec3::new(i % side, (i / side) % side, i / (side * side)) - n;
        let home = owned(at, radius).filter(|dir| dir.distance(eye) * radius <= f64::from(range));
        let Some(mut want) = home.and_then(|_| pick(cell(salt, at) | 1, at, shares, level)) else {
            continue;
        };
        want.metres = (want.dir.distance(eye) * radius) as f32;
        out.push(want);
    }
    out.sort_unstable_by(|a, b| a.metres.total_cmp(&b.metres).then(a.key.cmp(&b.key)));
}

/// Deals `wants`, nearest first, into the fixed `slots`: a group no longer wanted leaves, one wanted
/// again stays, and each new one takes a free slot while one is left. Returns for each slot the index
/// in `wants` of the group it takes now, if any. No more than [`GROUPS`] groups are ever held.
pub fn deal(slots: &mut [Slot; GROUPS], wants: &[Want]) -> [Option<usize>; GROUPS] {
    let mut taken = [None; GROUPS];
    for slot in slots.iter_mut().filter(|s| s.key != 0) {
        slot.leaving = !wants.iter().any(|w| w.key == slot.key);
    }
    for (index, want) in wants.iter().enumerate() {
        if slots.iter().any(|s| s.key == want.key) {
            continue;
        }
        let Some(free) = slots.iter().position(|s| s.key == 0) else {
            break;
        };
        slots[free] = Slot {
            key: want.key,
            leaving: false,
        };
        taken[free] = Some(index);
    }
    taken
}

#[cfg(test)]
#[path = "tests_cells.rs"]
mod tests;
