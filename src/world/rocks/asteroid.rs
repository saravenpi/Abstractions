//! What an asteroid yields when mined: its mass shared among the minerals the world knows.
//!
//! The belt in `universe` says what kind a rock is and what that kind is made of, by mass, see
//! [`makeup`]. This module names each part as the mineral the world knows, so that mining reads
//! one place.

use super::stone::Mineral;
use crate::universe::belts::makeup::{Part, makeup};
use crate::universe::{Asteroid, AsteroidKind};

/// Returns the mineral the part `part` of an asteroid is mined as: anhydrous silicate as basalt,
/// magnetite as ironstone, iron-nickel as siderite, cobalt as cobaltite and the platinum group
/// metals as osmium.
pub fn mined_as(part: Part) -> Mineral {
    match part {
        Part::Clay => Mineral::Clay,
        Part::Silicate => Mineral::Basalt,
        Part::Magnetite => Mineral::Ironstone,
        Part::Troilite => Mineral::Troilite,
        Part::Kerogen => Mineral::Kerogen,
        Part::IronNickel => Mineral::Siderite,
        Part::Chromite => Mineral::Chromite,
        Part::Cobalt => Mineral::Cobaltite,
        Part::Platinum => Mineral::Osmium,
    }
}

/// Returns the minerals an asteroid of `kind` yields, each with its share of the rock's mass.
/// The shares add up to 1.
pub fn asteroid_yields(kind: AsteroidKind) -> impl Iterator<Item = (Mineral, f64)> {
    makeup(kind)
        .iter()
        .map(|&(part, share)| (mined_as(part), share))
}

/// Returns the kilograms of each mineral the whole of `rock` holds: its mass shared by the
/// makeup of its kind.
pub fn asteroid_yield(rock: &Asteroid) -> impl Iterator<Item = (Mineral, f64)> {
    let mass = rock.mass();
    asteroid_yields(rock.kind).map(move |(mineral, share)| (mineral, share * mass))
}
