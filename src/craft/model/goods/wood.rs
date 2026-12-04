//! The wood: a log, planks, a stick and charcoal.

use super::super::{Bore, Ink, Part, Rough, Skin, Turn};

/// Bark.
const BARK: Ink = Ink::Fixed(Skin::matte([0.085, 0.05, 0.03]));

/// The pale wood of a fresh cut.
const HEART: Ink = Ink::Fixed(Skin::matte([0.52, 0.36, 0.19]));

/// The darker rings of a cut.
const RING: Ink = Ink::Fixed(Skin::matte([0.36, 0.23, 0.11]));

/// Sawn wood.
const SAWN: Ink = Ink::Fixed(Skin::matte([0.44, 0.28, 0.13]));

/// Sawn wood of a lighter board.
const PALE: Ink = Ink::Fixed(Skin::matte([0.54, 0.36, 0.17]));

/// A dry stick.
const TWIG: Ink = Ink::Fixed(Skin::matte([0.27, 0.17, 0.08]));

/// Charcoal.
const COAL: Ink = Ink::Fixed(Skin::metal([0.02, 0.02, 0.024]));

/// A flat disc `r` wide.
const fn disc(r: f32) -> [[f32; 2]; 2] {
    [[0.0, r], [0.001, r]]
}

/// A log: bark over pale wood, its rings on each cut end, and the stub of a branch.
#[rustfmt::skip]
pub(super) const LOG: &[Part] = &[
    Part::Lathe(
        [[-0.26, 0.0, 0.0], [1.0, 0.0, 0.0]],
        &[[0.0, 0.128], [0.01, 0.14], [0.25, 0.146], [0.51, 0.138], [0.52, 0.128]],
        Turn::soft(14), BARK,
    ),
    Part::Lathe([[-0.2605, 0.0, 0.0], [-1.0, 0.0, 0.0]], &disc(0.116), Turn::round(14), HEART),
    Part::Lathe([[-0.262, 0.0, 0.0], [-1.0, 0.0, 0.0]], &disc(0.07), Turn::round(12), RING),
    Part::Lathe([[-0.2635, 0.0, 0.0], [-1.0, 0.0, 0.0]], &disc(0.03), Turn::round(10), HEART),
    Part::Lathe([[0.2605, 0.0, 0.0], [1.0, 0.0, 0.0]], &disc(0.116), Turn::round(14), HEART),
    Part::Lathe([[0.262, 0.0, 0.0], [1.0, 0.0, 0.0]], &disc(0.07), Turn::round(12), RING),
    Part::Lathe([[0.2635, 0.0, 0.0], [1.0, 0.0, 0.0]], &disc(0.03), Turn::round(10), HEART),
    Part::Lathe([[0.07, 0.1, 0.04], [0.25, 1.0, 0.4]], &[[0.0, 0.042], [0.085, 0.034]], Turn::round(10), BARK),
    Part::Lathe([[0.0897, 0.179, 0.0715], [0.25, 1.0, 0.4]], &disc(0.028), Turn::round(10), HEART),
];

/// Two sawn planks, one laid across the other.
#[rustfmt::skip]
pub(super) const PLANK: &[Part] = &[
    Part::Block([-0.3, -0.062, -0.12], [0.26, -0.004, 0.1], 0.006, SAWN),
    Part::Block([-0.302, -0.056, -0.114], [-0.3, -0.01, 0.094], 0.0, RING),
    Part::Block([0.26, -0.056, -0.114], [0.262, -0.01, 0.094], 0.0, RING),
    Part::Block([-0.24, 0.004, -0.09], [0.3, 0.062, 0.13], 0.006, PALE),
    Part::Block([-0.242, 0.01, -0.084], [-0.24, 0.056, 0.124], 0.0, RING),
    Part::Block([0.3, 0.01, -0.084], [0.302, 0.056, 0.124], 0.0, RING),
];

/// The line of the stick: a little crooked.
const STEM: &[[f32; 3]] = &[
    [-0.3, -0.02, 0.0],
    [-0.1, 0.012, 0.012],
    [0.08, -0.006, -0.012],
    [0.3, 0.03, 0.0],
];

/// The side shoot of the stick.
const SHOOT: &[[f32; 3]] = &[
    [0.07, -0.004, -0.01],
    [0.11, 0.035, 0.012],
    [0.14, 0.085, 0.03],
];

/// A dry stick with a side shoot and a pale cut at its thick end.
#[rustfmt::skip]
pub(super) const STICK: &[Part] = &[
    Part::Tube(STEM, &[0.024, 0.015], Bore::round(8), TWIG),
    Part::Tube(SHOOT, &[0.012, 0.005], Bore::round(6), TWIG),
    Part::Lathe([[-0.3005, -0.02, 0.0], [-1.0, 0.16, 0.06]], &disc(0.019), Turn::round(8), HEART),
];

/// A piece of charcoal as it is cut.
const fn piece(seed: u32) -> Rough {
    Rough {
        seed,
        level: 0,
        rough: 0.35,
        smooth: false,
    }
}

/// Three black blocks of charcoal with a dull sheen.
#[rustfmt::skip]
pub(super) const CHARCOAL: &[Part] = &[
    Part::Lump([-0.06, -0.04, 0.0], [0.2, 0.1, 0.12], piece(3), COAL),
    Part::Lump([0.1, 0.03, 0.06], [0.13, 0.08, 0.09], piece(5), COAL),
    Part::Lump([0.02, 0.07, -0.07], [0.1, 0.07, 0.08], piece(8), COAL),
];

/// The tables of this file.
#[cfg(test)]
pub(super) const TABLES: [&[Part]; 4] = [LOG, PLANK, STICK, CHARCOAL];
