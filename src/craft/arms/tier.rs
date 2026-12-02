//! Tiers of a weapon head: worked stone, smelted metal, and the alien matter that only deep veins
//! and other worlds give. The tier is read from the mineral the head is made of.

use crate::craft::matter::Mineral;

/// The tier of a weapon, from the mineral of its head.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tier {
    /// Knapped or ground stone.
    Stone,
    /// Metal ore.
    Metal,
    /// Superhard or superdense matter: carbide, corundum, tungsten, osmium, lonsdaleite.
    Alien,
}

/// The minerals a weapon head is made of, best first: a recipe takes the best the pack holds.
/// Each holds an edge (Mohs hardness 3 or more).
pub const HEADS: [Mineral; 16] = [
    Mineral::Lonsdaleite,
    Mineral::Moissanite,
    Mineral::Corundum,
    Mineral::Wolframite,
    Mineral::Osmium,
    Mineral::Chromite,
    Mineral::Ilmenite,
    Mineral::Cobaltite,
    Mineral::Siderite,
    Mineral::Ironstone,
    Mineral::Copper,
    Mineral::Jade,
    Mineral::Quartz,
    Mineral::Flint,
    Mineral::Obsidian,
    Mineral::Basalt,
];

impl Tier {
    /// Every tier, lowest first.
    pub const ALL: [Tier; 3] = [Tier::Stone, Tier::Metal, Tier::Alien];

    /// Returns the tier of a head of `mineral`.
    pub fn of(mineral: Mineral) -> Tier {
        match mineral {
            Mineral::Lonsdaleite
            | Mineral::Moissanite
            | Mineral::Corundum
            | Mineral::Wolframite
            | Mineral::Osmium => Tier::Alien,
            Mineral::Chromite
            | Mineral::Ilmenite
            | Mineral::Cobaltite
            | Mineral::Siderite
            | Mineral::Ironstone
            | Mineral::Copper
            | Mineral::Pyrite
            | Mineral::Galena => Tier::Metal,
            _ => Tier::Stone,
        }
    }

    /// Returns a head mineral of this tier, the one the tests and the dev armoury use.
    pub fn sample(self) -> Mineral {
        match self {
            Tier::Stone => Mineral::Flint,
            Tier::Metal => Mineral::Siderite,
            Tier::Alien => Mineral::Lonsdaleite,
        }
    }
}
