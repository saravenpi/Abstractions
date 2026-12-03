//! Shared test setup of the rocks: one world of each solid class.

use crate::universe::PlanetClass::{Barren, Desert, Ice, Lava, Ocean};
use crate::universe::{PlanetClass, PlanetRecord, Water};

/// Returns one world of each solid class: a warm ocean world, the temperate island world, a dry
/// desert, a frozen ice world, a dry lava world and an airless barren world.
pub fn worlds() -> [PlanetRecord; 6] {
    let island = PlanetRecord::TEMPERATE;
    let world = |class: PlanetClass, water: Water, temperature: f64, pressure: f64| PlanetRecord {
        class,
        water,
        temperature,
        pressure,
        ocean: if water == Water::None {
            0.0
        } else {
            island.ocean
        },
        ..island
    };
    let (warm, air) = (island.temperature, island.pressure);
    [
        PlanetRecord {
            ocean: 0.95,
            ..world(Ocean, Water::Liquid, 300.0, air)
        },
        island,
        world(Desert, Water::None, warm, air),
        world(Ice, Water::Ice, 210.0, air),
        world(Lava, Water::None, 950.0, air),
        world(Barren, Water::None, warm, 0.0),
    ]
}
