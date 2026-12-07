//! What each kind of asteroid is made of, by mass, and the densities that follow from it.
//!
//! The shares follow the meteorites each kind matches (Hutchison 2004, "Meteorites: A Petrologic,
//! Chemical and Isotopic Synthesis", Cambridge University Press): CI and CM chondrites for
//! carbon-rich rock, ordinary chondrites for stony rock, iron meteorites for metal. The grain
//! density is the harmonic mean of the part densities weighted by mass, and the bulk density
//! that grain density less the voids, see [`super::tune::POROSITY`].
//!
//! `world::rocks::asteroid_yields` gives each part as the mineral the world knows, and a test there
//! holds every density here equal to that mineral's.

use super::kind::{AsteroidKind, Structure};
use super::tune::POROSITY;

/// One part of an asteroid's rock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// Hydrated clay, serpentine and saponite.
    Clay,
    /// Anhydrous silicate, olivine and pyroxene, mined as basalt.
    Silicate,
    /// Magnetite, mined as ironstone.
    Magnetite,
    /// Troilite, FeS.
    Troilite,
    /// Kerogen, the insoluble organic matter.
    Kerogen,
    /// Iron-nickel metal, mined as siderite.
    IronNickel,
    /// Chromite.
    Chromite,
    /// Cobalt in the metal, mined as cobaltite.
    Cobalt,
    /// The platinum group metals, mined as osmium.
    Platinum,
}

impl Part {
    /// Returns the density in kilograms per cubic metre of the mineral the part is mined as.
    pub fn density(self) -> f64 {
        match self {
            Part::Clay => 2600.0,
            Part::Silicate => 3000.0,
            Part::Magnetite => 5260.0,
            Part::Troilite => 4610.0,
            Part::Kerogen => 1300.0,
            Part::IronNickel => 7850.0,
            Part::Chromite => 4800.0,
            Part::Cobalt => 6330.0,
            Part::Platinum => 22590.0,
        }
    }
}

/// Carbon-rich rock: mostly hydrated clay, the water held in its layers, then anhydrous
/// silicate, magnetite, troilite and about 4 percent kerogen.
const CARBON: [(Part, f64); 5] = [
    (Part::Clay, 0.70),
    (Part::Silicate, 0.15),
    (Part::Magnetite, 0.06),
    (Part::Troilite, 0.05),
    (Part::Kerogen, 0.04),
];

/// Stony rock: silicates, grains of iron-nickel metal, troilite and a little chromite.
const STONY: [(Part, f64); 4] = [
    (Part::Silicate, 0.765),
    (Part::IronNickel, 0.18),
    (Part::Troilite, 0.05),
    (Part::Chromite, 0.005),
];

/// Metal rock: iron-nickel, troilite nodules, half a percent of cobalt and some 20 parts per
/// million of the platinum group metals.
const METAL: [(Part, f64); 4] = [
    (Part::IronNickel, 0.98298),
    (Part::Troilite, 0.012),
    (Part::Cobalt, 0.005),
    (Part::Platinum, 0.00002),
];

/// Returns the parts of rock of `kind`, each with its share of the mass. The shares add up to 1.
pub fn makeup(kind: AsteroidKind) -> &'static [(Part, f64)] {
    match kind {
        AsteroidKind::Carbon => &CARBON,
        AsteroidKind::Stony => &STONY,
        AsteroidKind::Metal => &METAL,
    }
}

/// Returns the density in kilograms per cubic metre of the grains of rock of `kind`, without
/// voids: `1 / sum(w / rho)` over its parts. About 2,690 for carbon-rich rock, 3,450 for stony and
/// 7,780 for metal.
pub fn grain(kind: AsteroidKind) -> f64 {
    let volume: f64 = makeup(kind)
        .iter()
        .map(|&(part, share)| share / part.density())
        .sum();
    1.0 / volume
}

/// Returns the bulk density in kilograms per cubic metre of rock of `kind` held together as
/// `structure`: its grain density less its voids.
pub fn bulk(kind: AsteroidKind, structure: Structure) -> f64 {
    let (rubble, monolith) = POROSITY[kind as usize];
    let voids = match structure {
        Structure::Rubble => rubble,
        Structure::Monolith => monolith,
    };
    grain(kind) * (1.0 - voids)
}
