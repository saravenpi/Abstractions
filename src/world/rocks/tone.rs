//! The colour of every mineral: one sRGB table, the colour the eye sees, from which the linear colour
//! of the meshes and the lights is derived, so a stone looks the same in the pack, in the hand, in a
//! cave and as a round in flight.

use bevy::prelude::{LinearRgba, Srgba};

use super::Mineral;

impl Mineral {
    /// Returns the sRGB colour of the stone, each channel 0 to 1: dark basalt and obsidian, grey
    /// flint, cold white ice and quartz, green jade and malachite, red-brown ironstone, yellow
    /// brimstone and pyrite, grey meteoric iron, orange copper, lead-grey galena, reddish
    /// silver-white cobaltite, red cinnabar and corundum, violet amethyst, black ilmenite and
    /// chromite, pale cryolite, brownish-black wolframite, blue-grey osmium, green-blue moissanite and
    /// pale gold lonsdaleite, dark green-black clay, black kerogen and bronze troilite.
    pub fn srgb(self) -> [f32; 3] {
        match self {
            Mineral::Basalt => [0.35, 0.35, 0.37],
            Mineral::Obsidian => [0.19, 0.19, 0.22],
            Mineral::Flint => [0.58, 0.56, 0.52],
            Mineral::Ice => [0.85, 0.91, 0.95],
            Mineral::Quartz => [0.92, 0.92, 0.94],
            Mineral::Jade => [0.41, 0.70, 0.55],
            Mineral::Ironstone => [0.60, 0.41, 0.37],
            Mineral::Malachite => [0.38, 0.77, 0.63],
            Mineral::Brimstone => [0.94, 0.90, 0.38],
            Mineral::Siderite => [0.51, 0.53, 0.57],
            Mineral::Copper => [0.865, 0.62, 0.46],
            Mineral::Pyrite => [0.90, 0.82, 0.48],
            Mineral::Galena => [0.69, 0.70, 0.735],
            Mineral::Cobaltite => [0.84, 0.78, 0.78],
            Mineral::Cinnabar => [0.89, 0.26, 0.20],
            Mineral::Amethyst => [0.76, 0.53, 0.875],
            Mineral::Ilmenite => [0.24, 0.23, 0.26],
            Mineral::Cryolite => [0.86, 0.92, 0.94],
            Mineral::Chromite => [0.20, 0.19, 0.19],
            Mineral::Wolframite => [0.30, 0.27, 0.26],
            Mineral::Corundum => [0.88, 0.20, 0.32],
            Mineral::Osmium => [0.60, 0.66, 0.74],
            Mineral::Moissanite => [0.30, 0.85, 0.72],
            Mineral::Lonsdaleite => [0.96, 0.88, 0.55],
            Mineral::Clay => [0.22, 0.25, 0.21],
            Mineral::Kerogen => [0.09, 0.08, 0.08],
            Mineral::Troilite => [0.62, 0.52, 0.36],
        }
    }

    /// Returns the linear RGB colour of the stone, for meshes and lights: [`Mineral::srgb`]
    /// converted.
    pub fn linear(self) -> [f32; 3] {
        let [r, g, b] = self.srgb();
        let linear = LinearRgba::from(Srgba::rgb(r, g, b));
        [linear.red, linear.green, linear.blue]
    }
}
