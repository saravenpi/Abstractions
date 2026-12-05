//! Tests of the colour of bared rock: on every class of world, the rock a pit, a tunnel wall or a level
//! cut lays bare is a warm grey-brown, never the teal or blue that on the ground only water has.

use super::bedrock;
use crate::universe::{PlanetClass, PlanetRecord};
use crate::world::lands::Lands;
use crate::world::{Biome, Surface};

/// Heights in metres above the sea at which the rock of a region is read, from a dry sea bed to a summit.
const HEIGHTS: [f32; 5] = [-20.0, 0.5, 12.0, 60.0, 140.0];

/// Returns the lands of `class` under the temperate record, a hot bright one and a cold dense one: the
/// records that tint the rock the most each way.
fn worlds(class: PlanetClass) -> [Lands; 3] {
    let temperate = PlanetRecord {
        class,
        ..PlanetRecord::TEMPERATE
    };
    let hot = PlanetRecord {
        temperature: temperate.temperature + 400.0,
        flux: temperate.flux + 3.0,
        ..temperate
    };
    let cold = PlanetRecord {
        temperature: temperate.temperature - 400.0,
        pressure: temperate.pressure + 3.0,
        ..temperate
    };
    [temperate, hot, cold].map(|record| Lands::of(&record))
}

/// For each planet class, every biome and every height, bared rock has less blue than red and no more
/// blue than green, so its hue is warm and out of the teal and blue range.
#[test]
fn bared_rock_is_never_teal() {
    for class in PlanetClass::ALL {
        for lands in worlds(class) {
            for (biome, height) in Biome::ALL.into_iter().flat_map(|b| HEIGHTS.map(|h| (b, h))) {
                let (r, g, b) = bedrock(lands.rgb(Surface::Rock, biome, height));
                assert!(b < r && b <= g, "{class:?} {biome:?} {height}: {r} {g} {b}");
            }
        }
    }
}

/// Bared rock is a dark grey of little hue: its value stays under that of light stone and over that of
/// the soil it lies under, so the two layers of a dug wall read apart.
#[test]
fn bared_rock_is_a_dark_grey_apart_from_soil() {
    for lands in PlanetClass::ALL.into_iter().flat_map(worlds) {
        let (r, g, b) = bedrock(lands.rgb(Surface::Rock, Biome::Desert, 12.0));
        let value = (r + g + b) / 3.0;
        assert!((0.27..=0.43).contains(&value), "value {value}");
        assert!(r - b <= 0.12, "too much hue: {r} {b}");
    }
}
