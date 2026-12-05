//! The rows of a card that change with the kind of world: the air and the water of a solid
//! planet, or the cloud deck of a gas giant with no ground, and the moons and the rings.

use super::detail::Row;
use super::feel::{lift, tail};
use super::groups::{fact, stat};
use super::words::water;
use crate::ui::Icon;
use crate::ui::units::{distance, pressure_bar};
use crate::universe::{PlanetClass, PlanetSpec, Rings};

/// What the row of the pull of a gas giant says after its value.
pub const NO_GROUND: &str = "No ground";

/// Formats the rings of a planet by their inner and outer radius.
pub fn rings(rings: Rings) -> String {
    format!("{} to {}", distance(rings.inner), distance(rings.outer))
}

/// Returns true for a gas giant, which has a cloud deck and no ground.
pub fn is_giant(planet: &PlanetSpec) -> bool {
    planet.record.class == PlanetClass::GasGiant
}

/// Returns the row of the air of `planet`: its pressure in bar and, for a planet with ground,
/// what that air does for the wings of the player. A gas giant has no ground: its air is
/// measured at the cloud deck.
pub fn surface(planet: &PlanetSpec) -> Row {
    let pressure = planet.record.pressure;
    let bar = pressure_bar(pressure);
    match is_giant(planet) {
        true => stat(Icon::Pressure, "Deck air", bar, String::new()),
        false => stat(Icon::Air, "Air", bar, tail(lift(pressure))),
    }
}

/// Returns the row of the water of `planet`, for a planet with ground.
pub fn wet(planet: &PlanetSpec) -> Option<Row> {
    let value = water(&planet.record);
    (!is_giant(planet)).then(|| fact(Icon::Water, "Water", value))
}

/// Returns the rows that count the moons and give the rings of `planet`, for those it has. A
/// gas giant always says how many moons it has.
pub fn company(planet: &PlanetSpec) -> Vec<Row> {
    let count = (is_giant(planet) || planet.moons > 0)
        .then(|| fact(Icon::Moon, "Moons", planet.moons.to_string()));
    let ring = planet
        .rings
        .map(|ring| fact(Icon::Rings, "Rings", rings(ring)));
    count.into_iter().chain(ring).collect()
}
