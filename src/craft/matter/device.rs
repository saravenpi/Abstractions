//! Devices made at the workbench: the hand flashlight, the lead-acid cells it burns, the electric
//! breaker that burns them too, and the blasting charge.
//!
//! A lead-acid cell stores about 35 Wh per kilogram (https://en.wikipedia.org/wiki/Lead–acid_battery),
//! so a cell of [`CELL_MASS`] holds [`CELL_JOULES`]. The breaker weighs what its recipe takes, a
//! steel body over a copper motor: about 11 kg, the 11.4 kg of a demolition hammer of its blow
//! (https://www.bosch-professional.com/gb/en/products/x-0611336060). A breaker of the 30 kg class,
//! 62 J a blow (https://www.bosch-professional.com/gb/en/products/x-061130A060), would weigh more
//! than the 25 kg the robot carries under home gravity, so the breaker is the smaller one.

use serde::{Deserialize, Serialize};

use super::{ChargeKind, Material, Mineral, WoodKind};

/// Mass in kilograms of one lead-acid cell: lead plates, acid and a case.
pub const CELL_MASS: f32 = 0.25;

/// Specific energy of a lead-acid cell in joules per kilogram: 35 Wh/kg.
pub const LEAD_ACID: f32 = 35.0 * 3600.0;

/// Energy one charged cell holds, in joules: about 31.5 kJ, 8.75 Wh.
pub const CELL_JOULES: f32 = LEAD_ACID * CELL_MASS;

/// Units of siderite the breaker takes: its steel body, piston and point.
pub const BREAKER_STEEL: u16 = 11;

/// Units of copper the breaker takes: the windings of its motor.
pub const BREAKER_COPPER: u16 = 3;

/// Brimstone powders one blasting charge packs.
pub const BLAST_POWDER: u16 = 12;

/// Spark powders one blasting charge takes for its fuse: a core of powder in a cord.
pub const FUSE_POWDER: u16 = 1;

/// A made device the robot carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Device {
    /// A hand flashlight: a copper tube with a quartz lens over a carborundum emitter.
    Flashlight,
    /// A lead-acid cell that powers the flashlight and the breaker.
    Cell,
    /// An electric demolition hammer that breaks the ground on the power of the cells.
    Breaker,
    /// A charge of powder with a fuse, laid on the ground and set off after a delay.
    Blast,
}

impl Device {
    /// Plain lowercase name.
    pub fn name(self) -> &'static str {
        match self {
            Device::Flashlight => "flashlight",
            Device::Cell => "lead cell",
            Device::Breaker => "electric breaker",
            Device::Blast => "blasting charge",
        }
    }

    /// Physical mass in kilograms per item: a flashlight is mostly its copper tube, a breaker and a
    /// charge weigh what their recipes take.
    pub fn unit_mass(self) -> f32 {
        match self {
            Device::Flashlight => 0.3,
            Device::Cell => CELL_MASS,
            Device::Breaker => {
                f32::from(BREAKER_STEEL) * Mineral::Siderite.unit_mass()
                    + f32::from(BREAKER_COPPER) * Mineral::Copper.unit_mass()
            }
            Device::Blast => blast_mass() + powder_mass(ChargeKind::SparkPowder, FUSE_POWDER),
        }
    }

    /// Mechanical numbers of the outer part: the copper casing, or the case of a cell.
    pub fn material(self) -> Material {
        match self {
            Device::Flashlight => Mineral::Copper.material(),
            Device::Cell => WoodKind::Plank.material(),
            Device::Breaker => Mineral::Siderite.material(),
            Device::Blast => WoodKind::Plank.material(),
        }
    }
}

/// Returns the mass of `count` powders of `kind`, in kilograms.
fn powder_mass(kind: ChargeKind, count: u16) -> f32 {
    kind.unit_mass() * f32::from(count)
}

/// Returns the mass of the brimstone powder one blasting charge packs, in kilograms: what bursts.
pub fn blast_mass() -> f32 {
    powder_mass(ChargeKind::BrimstonePowder, BLAST_POWDER)
}
