//! Every mineral has measured numbers: the table of [`Mineral::material`] is split in two, and a
//! mineral in neither half would panic when it is first worked.

use crate::world::rocks::Mineral::{self, *};

/// Every mineral there is.
const ALL: [Mineral; 27] = [
    Basalt,
    Obsidian,
    Flint,
    Ice,
    Quartz,
    Jade,
    Ironstone,
    Malachite,
    Brimstone,
    Siderite,
    Copper,
    Pyrite,
    Galena,
    Cobaltite,
    Cinnabar,
    Amethyst,
    Ilmenite,
    Cryolite,
    Chromite,
    Wolframite,
    Corundum,
    Osmium,
    Moissanite,
    Lonsdaleite,
    Clay,
    Kerogen,
    Troilite,
];

/// Every mineral gives a material with a density, a stiffness and a hardness above zero.
#[test]
fn every_mineral_has_its_numbers() {
    for mineral in ALL {
        let material = mineral.material();
        assert!(material.density > 0.0, "{mineral:?}");
        assert!(material.stiffness > 0.0, "{mineral:?}");
        assert!(material.hardness > 0.0, "{mineral:?}");
    }
}
