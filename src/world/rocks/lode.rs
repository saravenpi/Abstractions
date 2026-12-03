//! Where a stone lies on one world: on its rocks, in a seam some depth down, or not at all. It
//! reads the same tables that place the stone, [`Mineral::lies_on`] and the seams, so a hint
//! written from it never names a depth the ground does not keep.

use super::Mineral;
use crate::universe::PlanetRecord;

/// Where a stone lies on one world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lode {
    /// It crops out: it is broken off the rocks of the ground.
    Rocks,
    /// It lies in a seam that starts this many metres down.
    Seam(f32),
    /// It is not found on this world.
    Away,
}

impl Mineral {
    /// Returns where this stone lies on the world of `record`: on its rocks first, else in a
    /// seam under it, else nowhere.
    pub fn lode(self, record: &PlanetRecord) -> Lode {
        if self.lies_on(record) {
            return Lode::Rocks;
        }
        match self.seam() {
            Some((start, on)) if on.contains(&record.class) => Lode::Seam(start),
            _ => Lode::Away,
        }
    }
}
