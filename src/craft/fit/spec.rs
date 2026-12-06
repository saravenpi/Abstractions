//! The fittings and what each spends: its mass, the power it draws, the heat it makes, the heat
//! it sheds and the cargo it opens.

use serde::{Deserialize, Serialize};

use super::budget::radiated;
use super::point::Mount;
use super::tune::{
    BAY_CARGO, BAY_MASS, EMISSIVITY, FACES, HOT_RADIATOR, PUMP, RADIATOR, RADIATOR_PLANT,
};
use crate::craft::matter::{Material, Mineral};

/// A fitting of a mount point. Serialized in packs, chests and holds: add a new one at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Fitting {
    /// A cargo bay: opens more cargo slots in the hold.
    CargoBay,
    /// A radiator panel at 500 K.
    Radiator,
    /// A tungsten radiator at 1,000 K: sixteen times the light of each square metre at 500 K.
    HotRadiator,
}

/// What one fitting spends and gives, at full use.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spec {
    /// Mass in kilograms.
    pub mass: f32,
    /// Electric power drawn in watts. A source of power, such as a reactor, draws a negative
    /// amount.
    pub power: f32,
    /// Waste heat made in watts.
    pub heat: f32,
    /// Heat radiated to space in watts.
    pub shed: f32,
    /// Cargo slots it opens in the hold.
    pub cargo: usize,
    /// The kinds of mount it fits.
    pub mounts: &'static [Mount],
}

/// Every kind of mount.
const ANY: &[Mount] = &[Mount::Fixed, Mount::Turret];

/// A fixed mount only: what sits inside the frame.
const FIXED: &[Mount] = &[Mount::Fixed];

/// Returns the spec of a radiator of `(area, temperature, areal mass)`: two faces that radiate
/// at their temperature, the panel and its plant, and the pump.
fn radiator((area, temperature, areal): (f32, f32, f32)) -> Spec {
    Spec {
        mass: area * areal + RADIATOR_PLANT,
        power: PUMP,
        heat: 0.0,
        shed: FACES * EMISSIVITY * radiated(area, temperature),
        cargo: 0,
        mounts: ANY,
    }
}

impl Fitting {
    /// Every fitting, in the order the workshop lists them.
    pub const ALL: [Fitting; 3] = [Fitting::CargoBay, Fitting::Radiator, Fitting::HotRadiator];

    /// Returns what the fitting spends and gives.
    pub fn spec(self) -> Spec {
        match self {
            Fitting::CargoBay => Spec {
                mass: BAY_MASS,
                power: 0.0,
                heat: 0.0,
                shed: 0.0,
                cargo: BAY_CARGO,
                mounts: FIXED,
            },
            Fitting::Radiator => radiator(RADIATOR),
            Fitting::HotRadiator => radiator(HOT_RADIATOR),
        }
    }

    /// Returns true when the fitting goes on a mount of kind `mount` and that mount bears it.
    pub fn fits(self, mount: Mount) -> bool {
        let spec = self.spec();
        spec.mounts.contains(&mount) && spec.mass <= mount.bears()
    }

    /// Returns the plain lowercase name.
    pub fn name(self) -> &'static str {
        match self {
            Fitting::CargoBay => "cargo bay",
            Fitting::Radiator => "radiator",
            Fitting::HotRadiator => "hot radiator",
        }
    }

    /// Returns the mass in kilograms of one fitting.
    pub fn unit_mass(self) -> f32 {
        self.spec().mass
    }

    /// Returns what the fitting is mostly made of, for its fall and its bounds on the ground.
    pub fn material(self) -> Material {
        match self {
            Fitting::HotRadiator => Mineral::Wolframite.material(),
            Fitting::CargoBay | Fitting::Radiator => Mineral::Ironstone.material(),
        }
    }
}
