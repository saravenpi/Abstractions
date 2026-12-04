//! The tissues of animals: hide, bone, antler, shell, horn, fibre, glass, resin and a gland.

use super::super::{Bore, Cut, Ink, Part, Rough, Skin, Turn};
use super::plane::{TOP, up};

/// Tanned hide.
const PELT: Ink = Ink::Fixed(Skin::matte([0.36, 0.2, 0.1]));

/// Old ivory.
const IVORY: Ink = Ink::Fixed(Skin::matte([0.78, 0.72, 0.58]));

/// The brown of an antler.
const BEAM: Ink = Ink::Fixed(Skin::matte([0.42, 0.31, 0.19]));

/// The pale tip of a tine.
const TINE: Ink = Ink::Fixed(Skin::matte([0.7, 0.62, 0.46]));

/// Dark horn.
const HORN: Ink = Ink::Fixed(Skin::gem([0.085, 0.06, 0.045]));

/// Glossy shell.
const SHELL: Ink = Ink::Fixed(Skin::gem([0.3, 0.15, 0.07]));

/// Plant fibre.
const STALK: Ink = Ink::Fixed(Skin::matte([0.36, 0.34, 0.14]));

/// Living glass.
const SILICA: Ink = Ink::Fixed(Skin::gem([0.55, 0.78, 0.9]));

/// Amber.
const AMBER: Ink = Ink::Fixed(Skin::gem([0.75, 0.36, 0.04]));

/// The flesh of a gland.
const FLESH: Ink = Ink::Fixed(Skin::gem([0.55, 0.2, 0.26]));

/// A smooth ball as it is cut.
const fn ball(seed: u32) -> Rough {
    Rough {
        seed,
        level: 2,
        rough: 0.06,
        smooth: true,
    }
}

/// The outline of a pelt laid flat: four legs, a neck and a tail.
const PELT_EDGE: &[[f32; 2]] = &[
    [-0.27, -0.15],
    [-0.15, -0.11],
    [-0.1, -0.21],
    [0.0, -0.24],
    [0.1, -0.21],
    [0.15, -0.11],
    [0.27, -0.15],
    [0.2, 0.0],
    [0.27, 0.15],
    [0.15, 0.11],
    [0.08, 0.2],
    [0.0, 0.27],
    [-0.08, 0.2],
    [-0.15, 0.11],
    [-0.27, 0.15],
    [-0.2, 0.0],
];

/// A pelt laid flat.
pub(super) const HIDE: &[Part] = &[Part::Slab(TOP, PELT_EDGE, Cut::plate(0.024, 0.008), PELT)];

/// A long bone: a shaft that flares into two knuckles at each end.
#[rustfmt::skip]
pub(super) const BONE: &[Part] = &[
    Part::Lathe(
        [[-0.21, 0.0, 0.0], [1.0, 0.0, 0.0]],
        &[[0.0, 0.05], [0.06, 0.034], [0.21, 0.029], [0.36, 0.034], [0.42, 0.05]],
        Turn::soft(12), IVORY,
    ),
    Part::Lump([-0.24, 0.0, 0.04], [0.06, 0.055, 0.05], ball(1), IVORY),
    Part::Lump([-0.24, 0.0, -0.04], [0.06, 0.055, 0.05], ball(2), IVORY),
    Part::Lump([0.24, 0.0, 0.04], [0.06, 0.055, 0.05], ball(3), IVORY),
    Part::Lump([0.24, 0.0, -0.04], [0.06, 0.055, 0.05], ball(4), IVORY),
];

/// The beam of the antler.
const MAIN: &[[f32; 3]] = &[
    [-0.18, -0.22, 0.0],
    [-0.14, -0.06, 0.02],
    [-0.05, 0.07, 0.03],
    [0.08, 0.17, 0.0],
    [0.2, 0.24, -0.03],
];

/// The first tine.
const BROW: &[[f32; 3]] = &[
    [-0.14, -0.06, 0.02],
    [-0.22, 0.0, 0.06],
    [-0.27, 0.09, 0.09],
];

/// The second tine.
const BEZ: &[[f32; 3]] = &[[-0.05, 0.07, 0.03], [-0.09, 0.17, 0.05], [-0.1, 0.26, 0.06]];

/// The third tine.
const TREZ: &[[f32; 3]] = &[[0.08, 0.17, 0.0], [0.09, 0.25, 0.02], [0.12, 0.31, 0.03]];

/// An antler: a curved beam on its burr, with three tines.
#[rustfmt::skip]
pub(super) const ANTLER: &[Part] = &[
    Part::Tube(MAIN, &[0.042, 0.012], Bore::round(8), BEAM),
    Part::Lathe(
        [[-0.185, -0.24, 0.0], [0.24, 1.0, 0.12]], &[[0.0, 0.04], [0.012, 0.055], [0.03, 0.05]],
        Turn::soft(10), BEAM,
    ),
    Part::Tube(BROW, &[0.024, 0.004], Bore::round(6), TINE),
    Part::Tube(BEZ, &[0.02, 0.004], Bore::round(6), TINE),
    Part::Tube(TREZ, &[0.017, 0.004], Bore::round(6), TINE),
];

/// Three plates of shell, each lapping the next.
#[rustfmt::skip]
pub(super) const CUTICLE: &[Part] = &[
    Part::Lump([-0.13, -0.01, 0.0], [0.14, 0.07, 0.18], ball(5), SHELL),
    Part::Lump([0.0, 0.02, 0.0], [0.15, 0.085, 0.2], ball(6), SHELL),
    Part::Lump([0.13, -0.01, 0.0], [0.13, 0.065, 0.17], ball(7), SHELL),
];

/// The line of the horn.
const CURVE: &[[f32; 3]] = &[
    [-0.2, -0.15, 0.0],
    [-0.12, -0.02, 0.0],
    [0.0, 0.08, 0.0],
    [0.12, 0.13, 0.0],
    [0.24, 0.12, 0.0],
];

/// A curved horn with a pale ring at its root.
#[rustfmt::skip]
pub(super) const KERATIN: &[Part] = &[
    Part::Tube(CURVE, &[0.09, 0.075, 0.055, 0.032, 0.003], Bore::round(10), HORN),
    Part::Lathe(
        [[-0.215, -0.175, 0.0], [0.5, 0.86, 0.0]], &[[0.0, 0.085], [0.01, 0.098], [0.035, 0.094]],
        Turn::soft(10), TINE,
    ),
];

/// A bundle of three stalks tied with a strip.
#[rustfmt::skip]
pub(super) const FIBRE: &[Part] = &[
    Part::Tube(
        &[[-0.28, -0.03, -0.04], [0.0, -0.02, -0.035], [0.28, -0.04, -0.05]], &[0.04, 0.03], Bore::round(8),
        STALK,
    ),
    Part::Tube(
        &[[-0.27, -0.03, 0.045], [0.0, -0.02, 0.04], [0.29, -0.01, 0.06]], &[0.038, 0.028], Bore::round(8),
        STALK,
    ),
    Part::Tube(&[[-0.26, 0.035, 0.0], [0.0, 0.045, 0.0], [0.27, 0.05, 0.01]], &[0.036, 0.026], Bore::round(8), STALK),
    Part::Lathe([[-0.03, 0.0, 0.0], [1.0, 0.0, 0.0]], &[[0.0, 0.082], [0.05, 0.082]], Turn::round(10), PELT),
];

/// Three spires of living glass.
#[rustfmt::skip]
pub(super) const GLASS: &[Part] = &[
    Part::Lathe(up([0.0, -0.24, 0.0]), &[[0.0, 0.085], [0.36, 0.06], [0.52, 0.0]], Turn::facet(5), SILICA),
    Part::Lathe(
        [[-0.07, -0.24, 0.03], [-0.35, 1.0, 0.2]], &[[0.0, 0.06], [0.22, 0.045], [0.33, 0.0]], Turn::facet(5),
        SILICA,
    ),
    Part::Lathe(
        [[0.08, -0.24, -0.03], [0.4, 1.0, -0.2]], &[[0.0, 0.055], [0.17, 0.04], [0.27, 0.0]], Turn::facet(5),
        SILICA,
    ),
];

/// A drop of amber.
pub(super) const RESIN: &[Part] = &[Part::Lathe(
    up([0.0, -0.18, 0.0]),
    &[
        [0.0, 0.0],
        [0.03, 0.1],
        [0.11, 0.145],
        [0.2, 0.11],
        [0.3, 0.035],
        [0.35, 0.0],
    ],
    Turn::soft(14),
    AMBER,
)];

/// A gland: three lobes and the duct it was cut at.
#[rustfmt::skip]
pub(super) const GLAND: &[Part] = &[
    Part::Lump([-0.07, -0.03, 0.0], [0.15, 0.12, 0.13], ball(8), FLESH),
    Part::Lump([0.1, 0.0, 0.04], [0.11, 0.1, 0.1], ball(9), FLESH),
    Part::Lump([0.03, 0.07, -0.07], [0.09, 0.085, 0.085], ball(10), FLESH),
    Part::Tube(&[[0.14, 0.04, 0.05], [0.22, 0.12, 0.07], [0.25, 0.2, 0.06]], &[0.03, 0.016], Bore::round(8), IVORY),
];

/// The tables of this file.
#[cfg(test)]
pub(super) const TABLES: [&[Part]; 9] = [
    HIDE, BONE, ANTLER, CUTICLE, KERATIN, FIBRE, GLASS, RESIN, GLAND,
];
