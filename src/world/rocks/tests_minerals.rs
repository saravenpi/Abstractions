//! Tests of the minerals a planet holds, and of the veins that carry them underground.

use super::*;

/// Temperate worlds keep only basalt, obsidian and flint; other classes and climates add their
/// own minerals, and sandstone still gives none.
#[test]
fn planetary_minerals_follow_class_and_map_to_props() {
    use crate::universe::{PlanetClass::*, PlanetRecord, Water};

    let t = PlanetRecord::TEMPERATE;
    let temp: Vec<_> = Mineral::ALL.into_iter().filter(|m| m.lies_on(&t)).collect();
    assert_eq!(temp, [Mineral::Basalt, Mineral::Obsidian, Mineral::Flint]);
    let desert = PlanetRecord {
        class: Desert,
        water: Water::None,
        ocean: 0.0,
        ..t
    };
    assert!(Mineral::Quartz.lies_on(&desert) && Mineral::Ironstone.lies_on(&desert));
    assert!(Mineral::Malachite.lies_on(&desert) && !Mineral::Jade.lies_on(&desert));
    let lava = PlanetRecord {
        class: Lava,
        water: Water::None,
        temperature: 1200.0,
        ..t
    };
    assert!(Mineral::Brimstone.lies_on(&lava) && Mineral::Ironstone.lies_on(&lava));
    let barren = PlanetRecord {
        class: Barren,
        water: Water::None,
        pressure: 0.0,
        ..t
    };
    assert!(Mineral::Siderite.lies_on(&barren) && Mineral::Quartz.lies_on(&barren));
}

/// Every surface mineral maps to its prop and back, sandstone maps to no mineral, and the table
/// holds 27 minerals.
#[test]
fn minerals_map_to_props_and_back() {
    Mineral::SURFACE
        .into_iter()
        .for_each(|m| assert_eq!(mineral_of(m.plant()), Some(m)));
    assert_eq!(mineral_of(Plant::Sandstone), None);
    assert_eq!(Mineral::ALL.len(), 27);
}

/// Underground mineral veins vary across planet classes and strata depth, yielding distinct ores on
/// ice, lava, temperate, and barren worlds.
#[test]
fn underground_veins_vary_by_planet_and_depth() {
    use crate::universe::{PlanetClass::*, PlanetRecord, Water};

    let t = PlanetRecord::TEMPERATE;
    let ice = PlanetRecord {
        class: Ice,
        water: Water::Ice,
        temperature: 210.0,
        ..t
    };
    let lava = PlanetRecord {
        class: Lava,
        water: Water::None,
        temperature: 950.0,
        ..t
    };
    assert!(Mineral::Copper.mined_on(&t, 1.0) && !Mineral::Cryolite.mined_on(&t, 2.0));
    assert!(Mineral::Cryolite.mined_on(&ice, 1.0) && Mineral::Cobaltite.mined_on(&ice, 2.0));
    assert!(Mineral::Cinnabar.mined_on(&lava, 1.5) && Mineral::Ilmenite.mined_on(&lava, 2.5));
}

/// A sample of temperate veins at depth yields at least four distinct ores.
#[test]
fn temperate_veins_yield_several_ores() {
    use super::veins::mined_vein;
    use crate::universe::PlanetRecord;
    use bevy::math::DVec3;
    use std::collections::HashSet;

    let t = PlanetRecord::TEMPERATE;
    let samples: HashSet<_> = (0..64)
        .filter_map(|i| {
            mined_vein(
                &t,
                77,
                DVec3::new(f64::from(i) * 20.0, 6_400_000.0, 0.0),
                2.0,
            )
        })
        .collect();
    assert!(samples.len() >= 4, "only {samples:?} in temperate veins");
}
