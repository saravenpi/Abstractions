//! The recurve bow, standing along Y: a carved riser with a leather grip and a brass rest, two
//! flat limbs that bend back toward the archer and curl forward at their tips, accent nocks and a
//! string with its serving behind the grip.

use super::super::{Bore, Cut, Ink, Part, Skin, Turn};
use super::{ACCENT, ASH, BRASS, PLATE, WOOD, side};

/// The leather of the grip.
const LEATHER: Ink = Ink::Fixed(Skin::matte([0.07, 0.04, 0.025]));

/// The riser seen from the side, its back toward the target.
const RISER: &[[f32; 2]] = &[
    [-0.03, -0.11],
    [-0.038, -0.05],
    [-0.03, -0.02],
    [-0.03, 0.02],
    [-0.04, 0.03],
    [-0.038, 0.06],
    [-0.028, 0.11],
    [-0.005, 0.115],
    [0.008, 0.06],
    [0.016, 0.02],
    [0.012, -0.03],
    [0.004, -0.07],
    [-0.008, -0.115],
];

/// The wrap of the grip seen from the side.
const WRAP: &[[f32; 2]] = &[
    [-0.031, -0.024],
    [-0.031, 0.02],
    [0.017, 0.02],
    [0.013, -0.03],
];

/// The upper limb, from the riser to its tip.
const UPPER: &[[f32; 3]] = &[
    [0.0, 0.10, -0.012],
    [0.0, 0.19, 0.03],
    [0.0, 0.28, 0.085],
    [0.0, 0.36, 0.125],
    [0.0, 0.42, 0.13],
    [0.0, 0.46, 0.11],
    [0.0, 0.475, 0.09],
];

/// The lower limb, from the riser to its tip.
const LOWER: &[[f32; 3]] = &[
    [0.0, -0.10, -0.012],
    [0.0, -0.19, 0.03],
    [0.0, -0.28, 0.085],
    [0.0, -0.36, 0.125],
    [0.0, -0.42, 0.13],
    [0.0, -0.46, 0.11],
    [0.0, -0.475, 0.09],
];

/// The widths of a limb, from the riser to its tip.
const LIMB: &[f32] = &[0.02, 0.011];

/// The section of a limb: a flat strap as wide as the bow is thick.
const STRAP: Bore = Bore::round(8).strap(0.28, [1.0, 0.0, 0.0]);

/// A recurve bow.
#[rustfmt::skip]
pub(super) const BOW: &[Part] = &[
    Part::Slab(side(0.0), RISER, Cut::plate(0.036, 0.01), WOOD),
    Part::Slab(side(0.0), WRAP, Cut::plate(0.039, 0.011), LEATHER),
    Part::Block([-0.022, 0.03, -0.039], [0.0, 0.036, -0.02], 0.001, BRASS),
    Part::Tube(UPPER, LIMB, STRAP, ASH),
    Part::Tube(LOWER, LIMB, STRAP, ASH),
    Part::Block([-0.009, 0.462, 0.086], [0.009, 0.482, 0.1], 0.003, ACCENT),
    Part::Block([-0.009, -0.482, 0.086], [0.009, -0.462, 0.1], 0.003, ACCENT),
    Part::Tube(&[[0.0, 0.468, 0.104], [0.0, -0.468, 0.104]], &[0.0016], Bore::round(5), PLATE),
    Part::Tube(&[[0.0, 0.05, 0.104], [0.0, -0.05, 0.104]], &[0.0028], Bore::round(6), LEATHER),
    Part::Lathe([[0.0, 0.085, -0.03], [0.0, 0.0, -1.0]], &[[0.0, 0.006], [0.003, 0.005]], Turn::round(8), BRASS),
    Part::Lathe([[0.0, -0.085, -0.03], [0.0, 0.0, -1.0]], &[[0.0, 0.006], [0.003, 0.005]], Turn::round(8), BRASS),
];
