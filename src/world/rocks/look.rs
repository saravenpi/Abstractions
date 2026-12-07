//! The look of every mineral, from how the real one looks: the habit its crystals grow in, the grain its
//! surface shows, how metallic and how rough it is, its refractive index, and the crust weather leaves on
//! its open faces. The mesh builders read the habit, the stone shader the rest.
//!
//! Habits and lustres: https://en.wikipedia.org/wiki/Quartz (six-sided prism ending in a pyramid, vitreous),
//! https://en.wikipedia.org/wiki/Galena (cubes, bright metallic, tarnishes dull grey),
//! https://en.wikipedia.org/wiki/Pyrite (striated cubes, metallic, tarnishes dull and iridescent),
//! https://en.wikipedia.org/wiki/Native_copper (arborescent, tarnishes black or green),
//! https://en.wikipedia.org/wiki/Malachite (botryoidal, banded), https://en.wikipedia.org/wiki/Hematite
//! (botryoidal kidney ore, metallic, earthy red), https://en.wikipedia.org/wiki/Banded_iron_formation,
//! https://geology.com/minerals/sulfur.shtml (dipyramids, resinous), https://en.wikipedia.org/wiki/Iron_meteorite
//! (Widmanstätten lamellae, rust), https://en.wikipedia.org/wiki/Cobaltite and
//! https://en.wikipedia.org/wiki/Erythrite (pink cobalt bloom), https://en.wikipedia.org/wiki/Cinnabar
//! (rhombohedral to tabular, adamantine), https://en.wikipedia.org/wiki/Ilmenite (plates, leucoxene),
//! https://en.wikipedia.org/wiki/Wolframite (tabular to bladed), https://en.wikipedia.org/wiki/Chromite
//! (octahedra, granular), https://en.wikipedia.org/wiki/Corundum (hexagonal prisms),
//! https://en.wikipedia.org/wiki/Moissanite (hexagonal plates), https://en.wikipedia.org/wiki/Flint (white
//! cortex), https://en.wikipedia.org/wiki/Basalt (weathers yellow-brown), http://webmineral.com/data/Ice.shtml.
//! Refractive indices: https://physicallybased.info/ and the pages above; reflectance from them by
//! https://google.github.io/filament/Filament.md.html. Metallic stays near 0 or 1 as
//! https://marmoset.co/posts/physically-based-rendering-and-you-can-too/ asks, a submetallic ore at 0.7.

use super::Mineral;
use super::Mineral::*;

/// The shape the crystals of a mineral grow in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Habit {
    /// Six-sided prisms ending in a pyramid: quartz, ice, corundum.
    Prism,
    /// Cubes grown through each other: galena, pyrite.
    Cube,
    /// Pointed double pyramids: sulfur, chromite.
    Octahedron,
    /// Flat plates and blades: wolframite, ilmenite.
    Blade,
    /// Rounded grape-like lumps: malachite, kidney hematite.
    Botryoid,
    /// Branching twigs: native copper.
    Dendrite,
    /// One rounded lump with no crystal faces: basalt, a meteorite, a nugget.
    Massive,
}

/// The pattern the surface of a mineral shows, as the stone shader numbers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grain {
    /// Even, with a fine grain only.
    Plain = 0,
    /// Small specks of another shade.
    Flecks = 1,
    /// Thin crossing lines.
    Veins = 2,
    /// Concentric bands.
    Bands = 3,
    /// Clear, with a milky cloud inside.
    Clear = 4,
}

/// How one mineral looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The mineral.
    pub mineral: Mineral,
    /// The shape its crystals grow in.
    pub habit: Habit,
    /// The pattern of its surface.
    pub grain: Grain,
    /// How metallic it is, 0 to 1.
    pub metallic: f32,
    /// Perceptual roughness of a fresh face, 0 to 1.
    pub roughness: f32,
    /// Refractive index of a dielectric, or 0 for a metal.
    pub index: f32,
    /// sRGB colour of the crust weather leaves on it, each channel 0 to 1.
    pub crust: [f32; 3],
    /// Share of a face open to the sky the crust covers, 0 to 1.
    pub weather: f32,
}

impl Look {
    /// Returns the reflectance of the standard material for a face of this mineral: the share of light a
    /// dielectric reflects head on, F0 = ((n - 1) / (n + 1))², written as `0.16 * reflectance²`, at most 1;
    /// 0.5 for a metal, whose reflectance its colour gives.
    pub fn reflectance(&self) -> f32 {
        if self.index <= 1.0 {
            return 0.5;
        }
        let f0 = ((self.index - 1.0) / (self.index + 1.0)).powi(2);
        (f0 / 0.16).sqrt().min(1.0)
    }
}

/// Returns the look of `mineral`: its `habit` and `grain`, `[metallic, roughness, index]` and the crust
/// `[r, g, b, weather]`.
const fn look(
    mineral: Mineral,
    habit: Habit,
    grain: Grain,
    finish: [f32; 3],
    crust: [f32; 4],
) -> Look {
    Look {
        mineral,
        habit,
        grain,
        metallic: finish[0],
        roughness: finish[1],
        index: finish[2],
        crust: [crust[0], crust[1], crust[2]],
        weather: crust[3],
    }
}

use Grain::*;
use Habit::*;

/// The look of every mineral, in the order of [`Mineral::ALL`].
#[rustfmt::skip]
const LOOKS: [Look; 27] = [
    look(Basalt, Massive, Flecks, [0.0, 0.85, 1.60], [0.55, 0.42, 0.28, 0.35]),
    look(Obsidian, Massive, Clear, [0.0, 0.08, 1.49], [0.42, 0.42, 0.44, 0.15]),
    look(Flint, Massive, Plain, [0.0, 0.35, 1.544], [0.86, 0.83, 0.76, 0.55]),
    look(Ice, Prism, Clear, [0.0, 0.06, 1.31], [0.94, 0.96, 0.99, 0.45]),
    look(Quartz, Prism, Clear, [0.0, 0.06, 1.544], [0.70, 0.52, 0.32, 0.15]),
    look(Jade, Massive, Veins, [0.0, 0.4, 1.61], [0.55, 0.45, 0.30, 0.3]),
    look(Ironstone, Botryoid, Bands, [0.8, 0.3, 3.0], [0.62, 0.26, 0.16, 0.55]),
    look(Malachite, Botryoid, Bands, [0.0, 0.35, 1.8], [0.20, 0.42, 0.30, 0.15]),
    look(Brimstone, Octahedron, Plain, [0.0, 0.3, 2.04], [0.92, 0.90, 0.66, 0.25]),
    look(Siderite, Massive, Veins, [0.9, 0.4, 0.0], [0.48, 0.27, 0.15, 0.6]),
    look(Copper, Dendrite, Plain, [1.0, 0.35, 0.0], [0.29, 0.60, 0.48, 0.6]),
    look(Pyrite, Cube, Veins, [0.9, 0.2, 0.0], [0.55, 0.47, 0.30, 0.3]),
    look(Galena, Cube, Plain, [0.85, 0.25, 0.0], [0.42, 0.43, 0.45, 0.45]),
    look(Cobaltite, Cube, Plain, [0.85, 0.3, 0.0], [0.80, 0.36, 0.55, 0.35]),
    look(Cinnabar, Blade, Flecks, [0.0, 0.2, 2.9], [0.36, 0.13, 0.11, 0.2]),
    look(Amethyst, Prism, Clear, [0.0, 0.06, 1.544], [0.88, 0.86, 0.84, 0.05]),
    look(Ilmenite, Blade, Plain, [0.7, 0.4, 0.0], [0.62, 0.56, 0.44, 0.35]),
    look(Cryolite, Cube, Clear, [0.0, 0.3, 1.34], [0.90, 0.90, 0.88, 0.1]),
    look(Chromite, Octahedron, Flecks, [0.7, 0.45, 0.0], [0.36, 0.27, 0.20, 0.15]),
    look(Wolframite, Blade, Plain, [0.7, 0.35, 0.0], [0.40, 0.30, 0.22, 0.2]),
    look(Corundum, Prism, Clear, [0.0, 0.08, 1.77], [0.80, 0.78, 0.75, 0.05]),
    look(Osmium, Massive, Plain, [1.0, 0.25, 0.0], [0.55, 0.60, 0.70, 0.1]),
    look(Moissanite, Prism, Clear, [0.0, 0.04, 2.65], [0.80, 0.80, 0.80, 0.0]),
    look(Lonsdaleite, Octahedron, Clear, [0.0, 0.04, 2.4], [0.80, 0.80, 0.80, 0.0]),
    look(Clay, Massive, Plain, [0.0, 0.90, 1.56], [0.28, 0.30, 0.24, 0.45]),
    look(Kerogen, Massive, Flecks, [0.0, 0.92, 1.60], [0.14, 0.13, 0.13, 0.2]),
    look(Troilite, Massive, Veins, [0.85, 0.35, 0.0], [0.54, 0.44, 0.30, 0.35]),
];

impl Mineral {
    /// Returns how the mineral looks: its habit, grain, finish and weathered crust.
    pub fn look(self) -> Look {
        LOOKS[self as usize]
    }
}
