//! Crystals in dug ground: where a dug face crosses the core of a vein, a few small clusters of its
//! mineral stick out of the wall. Which cells grow one follows from the seed of the planet, the region
//! and the lattice cell alone, so the same wall grows the same crystals on every machine and after a
//! reload, and a wall dug away takes its crystals with it at the next mesh.
//!
//! A crystal is a rock: the pick breaks it up as it breaks a mineral node of a cave, and what was taken
//! is kept by the [`Taken`] ledger, which the world file saves and the players of a world share.

use bevy::prelude::*;

use super::key::RegionKey;
use super::tune::{CORE, CRYSTAL_ODDS, CRYSTAL_SCALE, CRYSTAL_SINK, CRYSTAL_SPACING, CRYSTALS};
use crate::universe::hash::{Rng, cell, child};
use crate::world::rocks::{Mineral, Rock, RockId, Taken};

/// Salt that keeps the crystals of dug ground apart from every other rock of the planet.
const CRYSTAL_SALT: u64 = 0xC457_A1D0_6E0D_E5ED;

/// The vein a dug triangle crosses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Band {
    /// The mineral of the vein.
    pub mineral: Mineral,
    /// The share of the colour of the mineral the ground takes, from 0 to 1.
    pub share: f32,
    /// How near the middle of the vein the triangle lies, from 0 to 1.
    pub near: f32,
}

/// A dug triangle in the core of a vein: a place a crystal may grow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outcrop {
    /// The lattice cell of the region the middle of the triangle lies in.
    pub cell: IVec3,
    /// The middle of the triangle, in the frame of the chunk.
    pub at: Vec3,
    /// The unit normal of the triangle, out of the ground.
    pub out: Vec3,
    /// The mineral of the vein.
    pub mineral: Mineral,
}

/// One crystal of a brick, in the frame of its chunk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crystal {
    /// Its identity in the quarry ledger.
    pub id: RockId,
    /// Where its foot lies, a little inside the wall.
    pub at: Vec3,
    /// The way it grows, out of the wall.
    pub out: Vec3,
    /// The mineral it yields.
    pub mineral: Mineral,
    /// Its scale before any of it is quarried.
    pub scale: f32,
}

impl Band {
    /// Returns the place a crystal may grow on a triangle of this vein in lattice cell `cell`, whose
    /// middle `at` and normal `out` are in the frame of the chunk, or nothing out of the core of the vein.
    pub fn outcrop(&self, cell: IVec3, (at, out): (Vec3, Vec3)) -> Option<Outcrop> {
        (self.near >= CORE).then_some(Outcrop {
            cell,
            at,
            out,
            mineral: self.mineral,
        })
    }
}

impl Crystal {
    /// Returns the rock the crystal is mined as with `left` of its mass left.
    pub fn rock(&self, left: f32) -> Rock {
        let scale = self.scale * left.cbrt();
        Rock {
            id: self.id,
            plant: self.mineral.plant(),
            scale,
            at: self.at,
            mid: self.at + self.out * (0.5 * scale),
            left,
            stone: Some(self.mineral),
        }
    }
}

/// Returns the identity of the crystal of lattice cell `at` of region `key` on the planet of `seed`.
pub fn id_of(seed: u64, key: RegionKey, at: IVec3) -> RockId {
    let parts = [u64::from(key.face), u64::from(key.x), u64::from(key.y)];
    let region = parts.into_iter().fold(seed ^ CRYSTAL_SALT, child);
    RockId(cell(region, at))
}

/// Returns the crystals of a brick of region `key` on the planet of `seed` whose surface crosses the
/// core of a vein at `outcrops`: one cell in [`CRYSTAL_ODDS`], picked by its identity alone, those
/// of the least identity first, [`CRYSTAL_SPACING`] metres apart and [`CRYSTALS`] at the most.
pub fn crystals(seed: u64, key: RegionKey, outcrops: &[Outcrop]) -> Vec<Crystal> {
    let grown = |outcrop: &Outcrop| {
        let id = id_of(seed, key, outcrop.cell);
        let scale = CRYSTAL_SCALE.0 + Rng::new(id.0).unit() as f32 * CRYSTAL_SCALE.1;
        id.0.is_multiple_of(CRYSTAL_ODDS).then_some(Crystal {
            id,
            at: outcrop.at - outcrop.out * CRYSTAL_SINK,
            out: outcrop.out,
            mineral: outcrop.mineral,
            scale,
        })
    };
    let mut found: Vec<Crystal> = outcrops.iter().filter_map(grown).collect();
    found.sort_by_key(|crystal| crystal.id);
    let mut kept: Vec<Crystal> = Vec::with_capacity(CRYSTALS);
    for crystal in found {
        let apart = |other: &Crystal| other.at.distance(crystal.at) >= CRYSTAL_SPACING;
        if kept.len() < CRYSTALS && kept.iter().all(apart) {
            kept.push(crystal);
        }
    }
    kept
}

/// Returns the crystals of `crystals` that still stand, each with the share of its mass `taken` leaves
/// it: none that was quarried away.
pub fn standing(crystals: &[Crystal], taken: &Taken) -> Vec<(Crystal, f32)> {
    let left = |crystal: &Crystal| (*crystal, taken.left(crystal.id));
    crystals
        .iter()
        .map(left)
        .filter(|(_, left)| *left > 0.0)
        .collect()
}
