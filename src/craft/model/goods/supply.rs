//! The supplies: a pouch of powder, a cartridge, a chest and a torch.

use super::super::{Cut, Ink, Part, Skin, Turn};
use super::plane::up;

/// The cloth of a pouch.
const CLOTH: Ink = Ink::Fixed(Skin::matte([0.24, 0.17, 0.09]));

/// Cord.
const CORD: Ink = Ink::Fixed(Skin::matte([0.55, 0.45, 0.3]));

/// Brass.
const BRASS: Ink = Ink::Fixed(Skin::metal([0.72, 0.52, 0.15]));

/// Iron.
const IRON: Ink = Ink::Fixed(Skin::metal([0.14, 0.15, 0.17]));

/// The wood of a chest.
const BOARD: Ink = Ink::Fixed(Skin::matte([0.3, 0.17, 0.07]));

/// The wood of its lid.
const LID: Ink = Ink::Fixed(Skin::matte([0.36, 0.21, 0.09]));

/// Tarred cloth.
const TAR: Ink = Ink::Fixed(Skin::matte([0.03, 0.025, 0.02]));

/// The outer flame.
const FLAME: Ink = Ink::Fixed(Skin::gem([1.0, 0.36, 0.03]));

/// The heart of the flame.
const GLOW: Ink = Ink::Fixed(Skin::gem([1.0, 0.82, 0.25]));

/// What the item gives: the dust of a powder or the bullet of a cartridge.
const OWN: Ink = Ink::Own(0);

/// A pouch tied at its neck, its powder showing at the mouth.
#[rustfmt::skip]
pub(super) const CHARGE: &[Part] = &[
    Part::Lathe(
        up([0.0, -0.22, 0.0]),
        &[
            [0.0, 0.0], [0.012, 0.12], [0.08, 0.172], [0.18, 0.16], [0.26, 0.09], [0.295, 0.048], [0.32, 0.055],
            [0.37, 0.095],
        ],
        Turn::soft(14), CLOTH,
    ),
    Part::Lathe(
        up([0.0, 0.066, 0.0]), &[[0.0, 0.05], [0.004, 0.058], [0.016, 0.058], [0.02, 0.05]], Turn::soft(12),
        CORD,
    ),
    Part::Lathe(up([0.0, 0.13, 0.0]), &[[0.0, 0.086], [0.04, 0.0]], Turn::round(12), OWN),
];

/// A cartridge: a rimmed brass case and its bullet.
#[rustfmt::skip]
pub(super) const BULLET: &[Part] = &[
    Part::Lathe(
        up([0.0, -0.26, 0.0]),
        &[[0.0, 0.086], [0.012, 0.086], [0.016, 0.07], [0.026, 0.07], [0.03, 0.08], [0.29, 0.08], [0.305, 0.073]],
        Turn::round(16), BRASS,
    ),
    Part::Lathe([[0.0, -0.2605, 0.0], [0.0, -1.0, 0.0]], &[[0.0, 0.03], [0.001, 0.03]], Turn::round(10), IRON),
    Part::Lathe(
        up([0.0, 0.04, 0.0]), &[[0.0, 0.072], [0.07, 0.07], [0.15, 0.048], [0.2, 0.018], [0.21, 0.0]],
        Turn::soft(16), OWN,
    ),
];

/// The plane of a view from one end of the chest: across +Z, up +Y.
const fn end(x: f32) -> [[f32; 3]; 3] {
    [[x, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]]
}

/// The arch of the lid seen from one end.
const ARCH: &[[f32; 2]] = &[
    [-0.18, 0.045],
    [0.18, 0.045],
    [0.18, 0.1],
    [0.13, 0.155],
    [0.0, 0.178],
    [-0.13, 0.155],
    [-0.18, 0.1],
];

/// A strap of iron over the lid seen from one end.
const STRAP: &[[f32; 2]] = &[
    [-0.188, 0.045],
    [0.188, 0.045],
    [0.188, 0.103],
    [0.135, 0.163],
    [0.0, 0.187],
    [-0.135, 0.163],
    [-0.188, 0.103],
];

/// A chest: a box of boards under an arched lid, bound with two iron straps, with a brass lock.
#[rustfmt::skip]
pub(super) const CHEST: &[Part] = &[
    Part::Block([-0.26, -0.2, -0.18], [0.26, 0.04, 0.18], 0.01, BOARD),
    Part::Slab(end(0.0), ARCH, Cut::plate(0.52, 0.01), LID),
    Part::Slab(end(-0.15), STRAP, Cut::plate(0.045, 0.004), IRON),
    Part::Slab(end(0.15), STRAP, Cut::plate(0.045, 0.004), IRON),
    Part::Block([-0.1725, -0.205, -0.188], [-0.1275, 0.04, 0.188], 0.004, IRON),
    Part::Block([0.1275, -0.205, -0.188], [0.1725, 0.04, 0.188], 0.004, IRON),
    Part::Block([-0.04, -0.03, 0.18], [0.04, 0.07, 0.2], 0.006, BRASS),
    Part::Lathe([[0.0, 0.01, 0.2], [0.0, 0.0, 1.0]], &[[0.0, 0.012], [0.003, 0.012]], Turn::round(8), IRON),
];

/// A torch: a wooden handle, a head of tarred cloth and its flame.
#[rustfmt::skip]
pub(super) const TORCH: &[Part] = &[
    Part::Lathe(up([0.0, -0.32, 0.0]), &[[0.0, 0.0], [0.006, 0.03], [0.3, 0.04]], Turn::soft(10), BOARD),
    Part::Lathe(up([0.0, -0.03, 0.0]), &[[0.0, 0.04], [0.02, 0.064], [0.1, 0.068], [0.13, 0.046]], Turn::soft(12), TAR),
    Part::Lathe(
        up([0.0, 0.085, 0.0]), &[[0.0, 0.05], [0.05, 0.08], [0.12, 0.055], [0.2, 0.014], [0.235, 0.0]],
        Turn::soft(12), FLAME,
    ),
    Part::Lathe(
        [[0.012, 0.09, 0.012], [0.0, 1.0, 0.0]], &[[0.0, 0.03], [0.04, 0.05], [0.1, 0.03], [0.15, 0.0]],
        Turn::soft(10), GLOW,
    ),
];

/// The tables of this file.
#[cfg(test)]
pub(super) const TABLES: [&[Part]; 4] = [CHARGE, BULLET, CHEST, TORCH];
