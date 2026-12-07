//! Electric devices made at the workbench: the hand flashlight and the lead-acid cells it burns.
//!
//! A lead-acid cell stores about 35 Wh per kilogram (https://en.wikipedia.org/wiki/Lead–acid_battery),
//! so a cell of [`CELL_MASS`] holds [`CELL_JOULES`].

use serde::{Deserialize, Serialize};

use super::{Material, Mineral, WoodKind};

/// Mass in kilograms of one lead-acid cell: lead plates, acid and a case.
pub const CELL_MASS: f32 = 0.25;

/// Specific energy of a lead-acid cell in joules per kilogram: 35 Wh/kg.
pub const LEAD_ACID: f32 = 35.0 * 3600.0;

/// Energy one charged cell holds, in joules: about 31.5 kJ, 8.75 Wh.
pub const CELL_JOULES: f32 = LEAD_ACID * CELL_MASS;

/// A made electric device the robot carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Device {
    /// A hand flashlight: a copper tube with a quartz lens over a carborundum emitter.
    Flashlight,
    /// A lead-acid cell that powers the flashlight.
    Cell,
}

impl Device {
    /// Plain lowercase name.
    pub fn name(self) -> &'static str {
        match self {
            Device::Flashlight => "flashlight",
            Device::Cell => "lead cell",
        }
    }

    /// Physical mass in kilograms per item: a flashlight is mostly its copper tube.
    pub fn unit_mass(self) -> f32 {
        match self {
            Device::Flashlight => 0.3,
            Device::Cell => CELL_MASS,
        }
    }

    /// Mechanical numbers of the outer part: the copper casing, or the case of a cell.
    pub fn material(self) -> Material {
        match self {
            Device::Flashlight => Mineral::Copper.material(),
            Device::Cell => WoodKind::Plank.material(),
        }
    }
}
