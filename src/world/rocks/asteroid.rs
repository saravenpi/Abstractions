//! What an asteroid yields when mined: its mass shared among the minerals the world knows.
//!
//! The belt in `universe` says what kind a rock is. This table says what that kind is made of,
//! by mass, in the stones and ores of [`Mineral`], so that mining reads one place. Shares follow
//! the meteorites each kind matches (Hutchison 2004, "Meteorites: A Petrologic, Chemical and
//! Isotopic Synthesis", Cambridge University Press).

use super::stone::Mineral;
use crate::universe::{Asteroid, AsteroidKind};

/// Carbon-rich rock, a CI or CM chondrite: mostly hydrated clay, the water held in its layers,
/// then anhydrous silicate (counted as basalt), magnetite (counted as ironstone), troilite and
/// about 4 percent organic kerogen.
const CARBON: [(Mineral, f64); 5] = [
    (Mineral::Clay, 0.70),
    (Mineral::Basalt, 0.15),
    (Mineral::Ironstone, 0.06),
    (Mineral::Troilite, 0.05),
    (Mineral::Kerogen, 0.04),
];

/// Stony rock, an ordinary chondrite: silicates (counted as basalt), grains of iron-nickel
/// metal, troilite and a little chromite.
const STONY: [(Mineral, f64); 4] = [
    (Mineral::Basalt, 0.765),
    (Mineral::Siderite, 0.18),
    (Mineral::Troilite, 0.05),
    (Mineral::Chromite, 0.005),
];

/// Metal rock, an iron meteorite: iron-nickel, troilite nodules, half a percent of cobalt
/// (counted as cobaltite) and some 20 parts per million of the platinum group metals, of which
/// the world knows osmium.
const METAL: [(Mineral, f64); 4] = [
    (Mineral::Siderite, 0.98298),
    (Mineral::Troilite, 0.012),
    (Mineral::Cobaltite, 0.005),
    (Mineral::Osmium, 0.00002),
];

/// Returns the minerals an asteroid of `kind` yields, each with its share of the rock's mass.
/// The shares add up to 1.
pub fn asteroid_yields(kind: AsteroidKind) -> &'static [(Mineral, f64)] {
    match kind {
        AsteroidKind::Carbon => &CARBON,
        AsteroidKind::Stony => &STONY,
        AsteroidKind::Metal => &METAL,
    }
}

/// Returns the kilograms of each mineral the whole of `rock` holds: its mass shared by the table
/// of its kind.
pub fn asteroid_yield(rock: &Asteroid) -> impl Iterator<Item = (Mineral, f64)> {
    let mass = rock.mass();
    asteroid_yields(rock.kind)
        .iter()
        .map(move |&(mineral, share)| (mineral, share * mass))
}
