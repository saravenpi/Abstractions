//! The vein field of a planet: bands where a smooth Perlin field, seeded from the planet and sampled
//! in planet space, crosses zero. A cave wall, a dug wall and a dug floor all read this one field, so a
//! vein runs unbroken from a cave into the rock the robot digs, and digging follows bands one can trace.
//!
//! Depth is measured down the local normal, from the drawn ground to the point, never along the axes
//! of the planet: soil lies over the first [`SOIL_DEPTH`] metres, the host stone under it, and a vein
//! carries the mineral [`mined_vein`] picks at its depth.

use bevy::math::DVec3;
use noise::{NoiseFn, Perlin};

use super::super::Mineral;
use super::super::tune::{SOIL_DEPTH, VEIN_SPAN, VEIN_TINT, VEIN_WIDTH};
use super::mined_vein;
use crate::universe::PlanetRecord;
use crate::world::Terrain;

/// Salt that keeps the veins apart from the other noise fields of the planet.
const VEIN_SALT: u32 = 0x5EA4_0E1E;

/// The vein field of one planet, continuous over the whole of it.
#[derive(Debug, Clone, Copy)]
pub struct Vein {
    /// The field the veins follow.
    noise: Perlin,
    /// The planet, whose class says which minerals its veins carry.
    record: PlanetRecord,
    /// The seed of the planet.
    seed: u64,
}

impl PartialEq for Vein {
    /// Returns true when both fields are those of the same planet: the noise follows from the seed.
    fn eq(&self, other: &Self) -> bool {
        self.seed == other.seed && self.record == other.record
    }
}

impl Vein {
    /// Returns the vein field of the planet of `(record, seed)`. Build it once per mesh or per cave:
    /// the field is the same for every caller on the planet.
    pub fn new(record: &PlanetRecord, seed: u64) -> Self {
        let mixed = (seed ^ (seed >> 32)) as u32 ^ VEIN_SALT;
        Self {
            noise: Perlin::new(mixed),
            record: *record,
            seed,
        }
    }

    /// Returns the seed of the planet the field belongs to.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Returns how near planet position `pos`, in metres from the planet centre, lies to the middle of
    /// a vein: 1 on it, falling smoothly to 0 at its edge and out of every vein.
    pub fn closeness(&self, pos: DVec3) -> f32 {
        let field = self.noise.get((pos / VEIN_SPAN).to_array()) as f32;
        (1.0 - field.abs() / VEIN_WIDTH).max(0.0)
    }

    /// Returns the metres of ground over planet position `pos` in `terrain`, down the local normal: the
    /// height the finest mesh draws over it minus its own height. Negative above the ground.
    pub fn depth(terrain: &Terrain, pos: DVec3) -> f32 {
        let at = terrain.locate(pos);
        terrain.mesh_height(at.x, at.z) - at.y
    }

    /// Returns the mineral of the vein at planet position `pos`, `depth` metres under the drawn ground:
    /// nothing in the soil, nothing in the host stone between the veins.
    pub fn mineral(&self, pos: DVec3, depth: f32) -> Option<Mineral> {
        self.tint(pos, depth).map(|(mineral, _)| mineral)
    }

    /// Returns the colour a wall takes at planet position `pos`, `depth` metres under the drawn ground:
    /// the mineral of the vein there and the share of its colour, strongest in the middle of the vein.
    /// Nothing in the soil or the host stone. Cheap enough to call once per vertex.
    pub fn tint(&self, pos: DVec3, depth: f32) -> Option<(Mineral, f32)> {
        if depth < SOIL_DEPTH {
            return None;
        }
        let near = self.closeness(pos);
        if near <= 0.0 {
            return None;
        }
        let mineral = mined_vein(&self.record, self.seed, pos, depth)?;
        Some((mineral, near.sqrt() * VEIN_TINT))
    }
}

/// Returns the mineral of the vein a dig strikes at planet position `pos`, `depth` metres under the
/// original ground, or nothing in the soil and the host stone, where the dig yields the surface stone.
pub fn vein_mineral(record: &PlanetRecord, seed: u64, pos: DVec3, depth: f32) -> Option<Mineral> {
    Vein::new(record, seed).mineral(pos, depth)
}
