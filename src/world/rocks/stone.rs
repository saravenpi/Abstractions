//! The stones a planet's geology leaves on the surface and underground, and which rock prop
//! shows each surface stone.

use serde::{Deserialize, Serialize};

use crate::universe::{NO_AIR, PlanetClass, PlanetRecord, Water};
use crate::world::propmesh::Plant;

/// A stone or ore mineral that can be quarried, dug underground, worked, or loaded as shot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mineral {
    /// Dark volcanic rock, on every solid world: heavy, hard, and tough for a stone.
    Basalt,
    /// Volcanic glass: the sharpest edge there is, and the most brittle.
    Obsidian,
    /// Chert grown from silica in water: hard, and knaps to a lasting edge.
    Flint,
    /// Frozen water: light, soft and brittle.
    Ice,
    /// Hexagonal silica crystal: hard and sharp, on dry, barren and cold worlds, and 1 m down on every
    /// solid world.
    Quartz,
    /// Green nephrite jade: the toughest stone, on island and ocean worlds with wide land or warm seas.
    Jade,
    /// Red-brown banded hematite, an iron ore: dense but brittle rock, on desert, lava and barren worlds.
    Ironstone,
    /// Banded green copper carbonate, soft and porous, on desert and dry island worlds.
    Malachite,
    /// Bright sulfur-yellow volcanic crystal outcrop, on lava and hot worlds.
    Brimstone,
    /// Meteoric iron-nickel (the old "siderite" meteorite class, not the FeCO3 carbonate): soft to
    /// scratch but the toughest, strongest metal. It crops out on barren, ice and thin-air worlds and
    /// lies buried 2 m down on every solid world.
    Siderite,
    /// Native copper, soft and tough: dug 0.6 m down on every solid world.
    Copper,
    /// Brassy iron sulfide that strikes a spark: dug on island, desert and lava worlds.
    Pyrite,
    /// Heavy lead-grey lead ore with a perfect cleavage: dug on island, ice and barren worlds.
    Galena,
    /// Reddish silver-white cobalt arsenide ore: dug on ocean, ice and barren worlds.
    Cobaltite,
    /// Red mercury sulfide, a source of sulfur: dug on desert and lava worlds.
    Cinnabar,
    /// Violet quartz from geodes: dug on ocean and island worlds.
    Amethyst,
    /// Black titanium-iron oxide ore: dug on desert, lava and barren worlds.
    Ilmenite,
    /// Pale sodium aluminium fluoride, soft and cold to the hand: dug under ice worlds.
    Cryolite,
    /// Black chromium-iron oxide ore: dug deep on desert, lava and barren worlds.
    Chromite,
    /// Dense brownish-black tungsten ore, soft for its weight: dug deep on ice, lava and barren worlds.
    Wolframite,
    /// Red aluminium oxide crystal, Mohs 9: dug 3.5 m down on every solid world.
    Corundum,
    /// Blue-grey native osmium, the densest element: hard but brittle, dug deep on ice, lava and barren
    /// worlds.
    Osmium,
    /// Green-blue silicon carbide crystal, Mohs 9.5: dug deep on desert, lava and barren worlds.
    Moissanite,
    /// Pale gold hexagonal impact diamond, Mohs 10: the rarest stone, dug deepest.
    Lonsdaleite,
    /// Hydrated clay, serpentine and saponite with water locked in its layers: most of a
    /// carbon-rich asteroid, soft and dark green-black.
    Clay,
    /// Kerogen, the black insoluble organic matter of carbon-rich asteroids: light, soft, a few
    /// percent of their mass.
    Kerogen,
    /// Troilite, the iron sulfide FeS of stony and metal asteroids, bronze and heavy, softer than
    /// pyrite.
    Troilite,
}

impl Mineral {
    /// The ten surface stones represented by visible rock outcrops, in stable order.
    pub const SURFACE: [Mineral; 10] = [
        Mineral::Basalt,
        Mineral::Obsidian,
        Mineral::Flint,
        Mineral::Ice,
        Mineral::Quartz,
        Mineral::Jade,
        Mineral::Ironstone,
        Mineral::Malachite,
        Mineral::Brimstone,
        Mineral::Siderite,
    ];

    /// The minerals found only in asteroids, on no world's ground.
    pub const SPACE: [Mineral; 3] = [Mineral::Clay, Mineral::Kerogen, Mineral::Troilite];

    /// Every mineral, surface rocks first, then underground and apex ores, then those of asteroids,
    /// in a stable order: the order of the enum, which the net and saves write as a number.
    pub const ALL: [Mineral; 27] = [
        Mineral::Basalt,
        Mineral::Obsidian,
        Mineral::Flint,
        Mineral::Ice,
        Mineral::Quartz,
        Mineral::Jade,
        Mineral::Ironstone,
        Mineral::Malachite,
        Mineral::Brimstone,
        Mineral::Siderite,
        Mineral::Copper,
        Mineral::Pyrite,
        Mineral::Galena,
        Mineral::Cobaltite,
        Mineral::Cinnabar,
        Mineral::Amethyst,
        Mineral::Ilmenite,
        Mineral::Cryolite,
        Mineral::Chromite,
        Mineral::Wolframite,
        Mineral::Corundum,
        Mineral::Osmium,
        Mineral::Moissanite,
        Mineral::Lonsdaleite,
        Mineral::Clay,
        Mineral::Kerogen,
        Mineral::Troilite,
    ];

    /// Returns true for a mineral found only in asteroids, see [`Mineral::SPACE`].
    pub fn from_space(self) -> bool {
        Mineral::SPACE.contains(&self)
    }

    /// Returns true when the planet of `record` has this stone exposed on its surface.
    pub fn lies_on(self, record: &PlanetRecord) -> bool {
        use PlanetClass::{Barren, Desert, GasGiant, Ice, Island, Lava, Ocean};
        let solid = record.class != GasGiant;
        let wet = record.water == Water::Liquid;
        let active = record.class == Lava || record.pressure >= NO_AIR;
        let dry = matches!(record.class, Desert | Barren | Ice);
        let hot = record.class == Lava || record.temperature > 330.0;
        match self {
            Mineral::Basalt => solid,
            Mineral::Obsidian => solid && active,
            Mineral::Flint => solid && wet,
            Mineral::Ice => solid && record.water == Water::Ice,
            Mineral::Quartz => solid && (dry || record.temperature < 280.0),
            Mineral::Jade => {
                solid
                    && matches!(record.class, Ocean | Island)
                    && wet
                    && (record.ocean < 0.55 || record.temperature > 294.0)
            }
            Mineral::Ironstone => solid && matches!(record.class, Desert | Lava | Barren),
            Mineral::Malachite => {
                solid && (record.class == Desert || (record.class == Island && record.ocean < 0.55))
            }
            Mineral::Brimstone => solid && hot,
            Mineral::Siderite => {
                solid && (matches!(record.class, Barren | Ice) || record.pressure < 0.4)
            }
            _ => false,
        }
    }

    /// Returns the surface rock prop for this stone when it crops out on the surface.
    pub fn surface_plant(self) -> Option<Plant> {
        match self {
            Mineral::Basalt => Some(Plant::Rock),
            Mineral::Obsidian => Some(Plant::Obsidian),
            Mineral::Flint => Some(Plant::Flint),
            Mineral::Ice => Some(Plant::IceRock),
            Mineral::Quartz => Some(Plant::Quartz),
            Mineral::Jade => Some(Plant::Jade),
            Mineral::Ironstone => Some(Plant::Ironstone),
            Mineral::Malachite => Some(Plant::Malachite),
            Mineral::Brimstone => Some(Plant::Brimstone),
            Mineral::Siderite => Some(Plant::Siderite),
            _ => None,
        }
    }

    /// Returns the rock prop that shows this stone on land, falling back to generic rock for deep ores.
    pub fn plant(self) -> Plant {
        self.surface_plant().unwrap_or(Plant::Rock)
    }
}

/// Returns the stone the rock prop `plant` is made of, or nothing for a prop the robot cannot break a
/// stone off.
pub fn mineral_of(plant: Plant) -> Option<Mineral> {
    match plant {
        Plant::Rock | Plant::Boulder => Some(Mineral::Basalt),
        Plant::Obsidian => Some(Mineral::Obsidian),
        Plant::Flint => Some(Mineral::Flint),
        Plant::IceRock => Some(Mineral::Ice),
        Plant::Quartz => Some(Mineral::Quartz),
        Plant::Jade => Some(Mineral::Jade),
        Plant::Ironstone => Some(Mineral::Ironstone),
        Plant::Malachite => Some(Mineral::Malachite),
        Plant::Brimstone => Some(Mineral::Brimstone),
        Plant::Siderite => Some(Mineral::Siderite),
        _ => None,
    }
}
