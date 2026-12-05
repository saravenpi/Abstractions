//! The lands of a planet: what its class and its sea do to the surfaces, the biomes and the life of the ground.

mod colour;
mod life;
mod materials;
mod paint;
mod strata;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_colour;
#[cfg(test)]
mod tests_materials;
#[cfg(test)]
mod tests_paint;
#[cfg(test)]
mod tests_strata;
#[cfg(test)]
mod tests_thrive;
pub(in crate::world) mod thrive;
mod tune;

pub use colour::{Reading, Verdure};
pub use materials::{GroundKind, KINDS};
#[cfg(test)]
pub use strata::rock_share;

use super::SEA_LEVEL;
use super::biome::Biome;
use super::surface::{Lines, Surface, bare_bed, classify, land_under};
use crate::universe::{PlanetClass, PlanetRecord};

/// The ground rules of one planet, read from its record.
///
/// The home planet and every world of seas and islands keep the rules the generator was tuned for. The other
/// classes bend them: one biome everywhere, bare sea floors, no snow where it is hot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lands {
    /// The class of the planet.
    class: PlanetClass,
    /// Whether a liquid fills the low ground.
    sea: bool,
    /// Subtle per-planet land tint in percent (100 = 1.00, neutral at the temperate reference).
    tint: [u8; 3],
}

impl Lands {
    /// Returns the ground rules of a planet with `record`.
    pub fn of(record: &PlanetRecord) -> Self {
        let base = PlanetRecord::TEMPERATE;
        let heat = ((record.temperature - base.temperature) / 400.0).clamp(-1.0, 1.0);
        let light = ((record.flux - base.flux) / 3.0).clamp(-1.0, 1.0);
        let air = ((record.pressure - base.pressure) / 3.0).clamp(-1.0, 1.0);
        let pct = |v: f64| ((1.0 + v) * 100.0).round().clamp(88.0, 112.0) as u8;
        let tint = match record.class {
            PlanetClass::Barren => [pct(0.05 * light - 0.04 * heat); 3],
            _ => [
                pct(0.08 * heat + 0.04 * light),
                pct(0.03 * light - 0.02 * air),
                pct(-0.08 * heat + 0.05 * air),
            ],
        };
        Self {
            class: record.class,
            sea: record.ocean > 0.0,
            tint,
        }
    }

    /// Returns true when a liquid fills the ground below sea level.
    pub fn has_sea(self) -> bool {
        self.sea
    }

    /// Returns true on a world of seas and islands, whose ground, sea floor and life are the ones of home.
    pub fn temperate(self) -> bool {
        matches!(self.class, PlanetClass::Ocean | PlanetClass::Island)
    }

    /// Returns true when the liquid of the planet is water, as at home.
    pub fn watery(self) -> bool {
        self.temperate() || self.class == PlanetClass::Desert
    }

    /// Returns the one biome that covers the whole planet, or nothing where the climate decides.
    ///
    /// Plants, creatures and sounds all follow the biome, so one answer here fits them all.
    pub fn biome(self) -> Option<Biome> {
        match self.class {
            PlanetClass::Ocean | PlanetClass::Island => None,
            PlanetClass::Ice => Some(Biome::Taiga),
            PlanetClass::Desert
            | PlanetClass::Lava
            | PlanetClass::Barren
            | PlanetClass::GasGiant => Some(Biome::Desert),
        }
    }

    /// Returns true when ponds may lie in the low inland ground: on a planet whose sea is water. The few a
    /// desert keeps are its oases.
    pub fn ponds(self) -> bool {
        self.sea && self.watery()
    }

    /// Returns what covers ground at `height` above the sea level, for a slope (rise over run) and a biome.
    ///
    /// Without a sea the old sea bed is dry land. A liquid that is not the water of home has a bare floor,
    /// and the hot classes have no snow.
    #[cfg(test)]
    pub fn surface(self, height: f32, slope: f32, biome: Biome) -> Surface {
        self.surface_under(height, slope, biome, Lines::of(biome))
    }

    /// Returns what covers ground at `height` as [`Lands::surface`] does, with the tree, rock and snow
    /// heights of `lines`, which the climate of the place gives on a planet large enough for plates.
    pub fn surface_under(self, height: f32, slope: f32, biome: Biome, lines: Lines) -> Surface {
        if self.sea && height <= SEA_LEVEL {
            return match self.temperate() {
                true => classify(height, slope, biome),
                false => bare_bed(height),
            };
        }
        match land_under(height, slope, biome, lines) {
            Surface::Snow if !self.snows() => Surface::Rock,
            surface => surface,
        }
    }
}
