//! What an asteroid yields when mined: its mass shared among the minerals the world knows.
//!
//! The belt in `universe` says what kind a rock is. This table says what that kind is made of,
//! by mass, in the stones and ores of [`Mineral`], so that mining reads one place.

use super::stone::Mineral;
use crate::universe::AsteroidKind;

/// Carbon-rich rock, a CI or CM chondrite: clay-bound water (counted as ice), magnetite (counted
/// as ironstone), iron sulfides and silicate. The 3.5 percent of organics left over has no
/// mineral yet.
const CARBON: [(Mineral, f64); 4] = [
    (Mineral::Basalt, 0.665),
    (Mineral::Ice, 0.15),
    (Mineral::Ironstone, 0.10),
    (Mineral::Pyrite, 0.05),
];

/// Stony rock, an ordinary chondrite: silicates, grains of iron-nickel metal, troilite (counted
/// as pyrite) and a little chromite.
const STONY: [(Mineral, f64); 4] = [
    (Mineral::Basalt, 0.765),
    (Mineral::Siderite, 0.18),
    (Mineral::Pyrite, 0.05),
    (Mineral::Chromite, 0.005),
];

/// Metal rock, an iron meteorite: iron-nickel, troilite, cobalt and a trace of the platinum
/// group metals, of which the world knows osmium.
const METAL: [(Mineral, f64); 4] = [
    (Mineral::Siderite, 0.98),
    (Mineral::Pyrite, 0.012),
    (Mineral::Cobaltite, 0.005),
    (Mineral::Osmium, 0.003),
];

/// Returns the minerals an asteroid of `kind` yields, each with its share of the rock's mass.
/// The shares add up to 1, or a little under for carbon-rich rock, whose organics have no
/// mineral.
pub fn asteroid_yields(kind: AsteroidKind) -> &'static [(Mineral, f64)] {
    match kind {
        AsteroidKind::Carbon => &CARBON,
        AsteroidKind::Stony => &STONY,
        AsteroidKind::Metal => &METAL,
    }
}
