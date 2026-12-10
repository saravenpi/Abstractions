//! Minerals: the stones a planet's geology leaves on the ground and underground.
//!
//! Hardness (Mohs) and density follow the measured mineral. An ore that no smelting turns into its
//! metal keeps the strength and toughness of the brittle ore, not of the metal: ironstone, galena,
//! cobaltite, ilmenite, chromite and wolframite are rock, while native copper, meteoric iron
//! (siderite) and the superhard crystals are what tools and plate are worth making from. Osmium
//! occurs native but is brittle. Sources: https://en.wikipedia.org/wiki/Wolframite (Mohs 4 to 4.5),
//! https://en.wikipedia.org/wiki/Nephrite (Mohs 6 to 6.5, 2.95 g/cm³),
//! https://en.wikipedia.org/wiki/Cobaltite (Mohs 5.5, 6.33 g/cm³),
//! https://en.wikipedia.org/wiki/Osmium (hard, brittle), https://en.wikipedia.org/wiki/Malachite
//! (Mohs 3.5 to 4), https://en.wikipedia.org/wiki/Galena (perfect cleavage),
//! https://en.wikipedia.org/wiki/Hematite (5.26 g/cm³), https://en.wikipedia.org/wiki/Cryolite
//! (Mohs 2.5 to 3), https://en.wikipedia.org/wiki/Silicon_carbide (K_IC about 3 to 4.6),
//! https://en.wikipedia.org/wiki/Serpentine_subgroup (2.5 to 2.6 g/cm³, Mohs 2.5 to 3.5),
//! https://en.wikipedia.org/wiki/Kerogen (about 1.2 to 1.4 g/cm³),
//! https://en.wikipedia.org/wiki/Troilite (4.61 g/cm³, Mohs 3.5 to 4). The stiffness, strength,
//! toughness and conductivity of clay, kerogen and troilite are estimates of the same order as
//! their kin: serpentinite, coal and pyrrhotite.

use super::Material;
use super::tune::UNIT_VOLUME;
pub use crate::world::rocks::Mineral;

impl Mineral {
    /// Returns the mass in kilograms of one unit of the stone: [`UNIT_VOLUME`] of it.
    pub fn unit_mass(self) -> f32 {
        self.material().density * UNIT_VOLUME
    }

    /// Returns the measured numbers of the stone or ore mineral: density kg/m³, stiffness GPa,
    /// strength MPa, toughness MPa·m^0.5, hardness Mohs, conductivity W/(m·K).
    pub fn material(self) -> Material {
        let [
            density,
            stiffness,
            strength,
            toughness,
            hardness,
            conductivity,
        ] = self.numbers().unwrap_or_else(|| self.more_numbers());
        Material {
            density,
            stiffness,
            strength,
            toughness,
            hardness,
            conductivity,
        }
    }

    /// Returns the measured numbers of the mineral, in the order of [`Mineral::material`], for the
    /// first fourteen minerals, and nothing for the rest, which [`Mineral::more_numbers`] lists.
    fn numbers(self) -> Option<[f32; 6]> {
        match self {
            Mineral::Basalt => Some([3000.0, 60.0, 25.0, 2.0, 6.0, 1.7]),
            Mineral::Obsidian => Some([2400.0, 70.0, 60.0, 0.75, 5.5, 1.2]),
            Mineral::Flint => Some([2600.0, 80.0, 100.0, 1.5, 7.0, 3.0]),
            Mineral::Ice => Some([917.0, 9.0, 1.5, 0.1, 1.5, 2.2]),
            Mineral::Quartz => Some([2650.0, 95.0, 130.0, 1.8, 7.0, 3.2]),
            Mineral::Jade => Some([2950.0, 110.0, 185.0, 4.2, 6.5, 2.8]),
            Mineral::Ironstone => Some([5260.0, 160.0, 160.0, 2.5, 6.0, 12.0]),
            Mineral::Malachite => Some([3900.0, 85.0, 70.0, 1.5, 4.0, 8.0]),
            Mineral::Brimstone => Some([2070.0, 28.0, 45.0, 0.8, 2.5, 0.4]),
            Mineral::Siderite => Some([7850.0, 200.0, 380.0, 6.5, 4.5, 45.0]),
            Mineral::Copper => Some([8960.0, 120.0, 210.0, 4.0, 3.0, 380.0]),
            Mineral::Pyrite => Some([5010.0, 145.0, 140.0, 1.9, 6.5, 19.0]),
            Mineral::Galena => Some([7500.0, 75.0, 60.0, 1.0, 2.5, 18.0]),
            Mineral::Cobaltite => Some([6330.0, 150.0, 130.0, 1.6, 5.5, 22.0]),
            _ => None,
        }
    }

    /// Returns the measured numbers of the minerals that [`Mineral::numbers`] does not list.
    fn more_numbers(self) -> [f32; 6] {
        match self {
            Mineral::Cinnabar => [8100.0, 45.0, 70.0, 1.2, 2.5, 3.0],
            Mineral::Amethyst => [2650.0, 105.0, 155.0, 2.1, 7.0, 3.5],
            Mineral::Ilmenite => [4720.0, 170.0, 140.0, 1.8, 5.5, 26.0],
            Mineral::Cryolite => [2950.0, 65.0, 95.0, 1.6, 2.75, 4.0],
            Mineral::Chromite => [4800.0, 180.0, 150.0, 1.8, 5.5, 30.0],
            Mineral::Wolframite => [7300.0, 120.0, 120.0, 1.6, 4.25, 65.0],
            Mineral::Corundum => [4020.0, 380.0, 480.0, 4.5, 9.0, 35.0],
            Mineral::Osmium => [22590.0, 550.0, 720.0, 1.5, 7.0, 110.0],
            Mineral::Moissanite => [3220.0, 450.0, 640.0, 4.6, 9.5, 90.0],
            Mineral::Lonsdaleite => [3510.0, 1100.0, 920.0, 8.8, 10.0, 220.0],
            Mineral::Clay => [2600.0, 40.0, 50.0, 0.8, 3.0, 2.5],
            Mineral::Kerogen => [1300.0, 8.0, 20.0, 0.5, 1.5, 0.3],
            Mineral::Troilite => [4610.0, 90.0, 100.0, 1.2, 3.75, 4.6],
            _ => unreachable!("numbers lists the first fourteen minerals"),
        }
    }
}
