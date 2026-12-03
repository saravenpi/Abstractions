//! Tiers of a weapon head: worked stone, smelted metal, and the alien matter that only deep veins
//! and other worlds give. The tier is read from the mineral the head is made of.

use crate::craft::matter::Mineral;

/// The tier of a weapon, from the mineral of its head.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tier {
    /// Knapped or ground stone.
    Stone,
    /// Native metal or a metal ore: copper, meteoric iron and the ores of iron, cobalt, titanium,
    /// chromium and tungsten. Pyrite and galena break too easily to hold a head.
    Metal,
    /// Superhard or superdense matter: moissanite, corundum, osmium, lonsdaleite.
    Alien,
}

/// The minerals a weapon head is made of, most common first: a recipe takes the ore chosen in the
/// workshop, else the first the pack holds, so a rare stone goes into a head only when the player
/// picks it. Each holds an edge (Mohs hardness 3 or more).
pub const HEADS: [Mineral; 16] = [
    Mineral::Basalt,
    Mineral::Flint,
    Mineral::Obsidian,
    Mineral::Quartz,
    Mineral::Jade,
    Mineral::Copper,
    Mineral::Ironstone,
    Mineral::Cobaltite,
    Mineral::Ilmenite,
    Mineral::Chromite,
    Mineral::Wolframite,
    Mineral::Siderite,
    Mineral::Corundum,
    Mineral::Osmium,
    Mineral::Moissanite,
    Mineral::Lonsdaleite,
];

impl Tier {
    /// Every tier, lowest first.
    pub const ALL: [Tier; 3] = [Tier::Stone, Tier::Metal, Tier::Alien];

    /// Returns the tier of a head of `mineral`.
    pub fn of(mineral: Mineral) -> Tier {
        match mineral {
            Mineral::Lonsdaleite | Mineral::Moissanite | Mineral::Corundum | Mineral::Osmium => {
                Tier::Alien
            }
            Mineral::Chromite
            | Mineral::Ilmenite
            | Mineral::Cobaltite
            | Mineral::Wolframite
            | Mineral::Siderite
            | Mineral::Ironstone
            | Mineral::Copper => Tier::Metal,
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
