//! The blades held by a hilt: the knife, the sword and the greatsword.

use super::super::{Cut, Edge, Part, Turn};
use super::{FLAT, HAFT, HEAD, LEATHER, TRIM, up};

/// The blade of the knife: one edge, a thick back and a clipped point.
const KNIFE_BLADE: &[[f32; 4]] = &[
    [0.05, -0.012, 0.02, 0.006],
    [0.10, -0.013, 0.026, 0.006],
    [0.17, -0.012, 0.027, 0.0055],
    [0.215, -0.008, 0.02, 0.004],
    [0.24, 0.002, 0.012, 0.003],
    [0.254, 0.008, 0.009, 0.001],
];

/// A short single-edged knife with a wrapped wooden handle and a small guard.
#[rustfmt::skip]
pub(super) const KNIFE: &[Part] = &[
    Part::Lathe(
        up(-0.10),
        &[[0.0, 0.0], [0.004, 0.013], [0.02, 0.0145], [0.07, 0.0125], [0.12, 0.0135], [0.14, 0.015], [0.146, 0.0]],
        Turn::soft(10), HAFT,
    ),
    Part::Lathe(
        up(-0.075), &[[0.0, 0.0145], [0.003, 0.0158], [0.085, 0.0148], [0.088, 0.0135]], Turn::round(10),
        LEATHER,
    ),
    Part::Block([-0.02, 0.041, -0.01], [0.03, 0.051, 0.01], 0.003, TRIM),
    Part::Blade(FLAT, KNIFE_BLADE, Edge::ONE, HEAD),
];

/// The blade of the sword: two edges that narrow to a point.
const SWORD_BLADE: &[[f32; 4]] = &[
    [0.076, -0.028, 0.028, 0.008],
    [0.12, -0.026, 0.026, 0.0075],
    [0.55, -0.02, 0.02, 0.006],
    [0.74, -0.016, 0.016, 0.005],
    [0.80, -0.009, 0.009, 0.004],
    [0.833, 0.0, 0.0, 0.001],
];

/// The crossguard of the sword seen flat, its ends turned toward the blade.
const SWORD_GUARD: &[[f32; 2]] = &[
    [-0.10, 0.056],
    [-0.107, 0.07],
    [-0.09, 0.08],
    [-0.03, 0.072],
    [0.0, 0.078],
    [0.03, 0.072],
    [0.09, 0.08],
    [0.107, 0.07],
    [0.10, 0.056],
    [0.02, 0.06],
    [-0.02, 0.06],
];

/// The profile of a pommel.
const POMMEL: &[[f32; 2]] = &[
    [0.0, 0.0],
    [0.006, 0.016],
    [0.02, 0.021],
    [0.034, 0.016],
    [0.04, 0.011],
];

/// A one-handed sword: a round pommel, a leather grip between two rings, a crossguard and a
/// two-edged blade.
#[rustfmt::skip]
pub(super) const SWORD: &[Part] = &[
    Part::Lathe(up(-0.125), POMMEL, Turn::soft(12), TRIM),
    Part::Lathe(up(-0.085), &[[0.0, 0.0125], [0.07, 0.0145], [0.145, 0.012]], Turn::soft(10), LEATHER),
    Part::Lathe(up(-0.088), &[[0.0, 0.0145], [0.006, 0.0145]], Turn::round(10), TRIM),
    Part::Lathe(up(0.05), &[[0.0, 0.0145], [0.006, 0.0145]], Turn::round(10), TRIM),
    Part::Slab(FLAT, SWORD_GUARD, Cut::plate(0.022, 0.006), TRIM),
    Part::Blade(FLAT, SWORD_BLADE, Edge::TWO, HEAD),
];

/// The blade of the greatsword: a blunt ricasso, two lugs, then a broad blade to its point.
const GREAT_BLADE: &[[f32; 4]] = &[
    [0.112, -0.022, 0.022, 0.011],
    [0.24, -0.022, 0.022, 0.011],
    [0.252, -0.05, 0.05, 0.009],
    [0.275, -0.037, 0.037, 0.009],
    [0.9, -0.031, 0.031, 0.007],
    [1.08, -0.023, 0.023, 0.005],
    [1.166, 0.0, 0.0, 0.001],
];

/// The crossguard of the greatsword seen flat: long, its ends swept down.
const GREAT_GUARD: &[[f32; 2]] = &[
    [-0.15, 0.078],
    [-0.165, 0.086],
    [-0.16, 0.104],
    [-0.04, 0.112],
    [0.0, 0.118],
    [0.04, 0.112],
    [0.16, 0.104],
    [0.165, 0.086],
    [0.15, 0.078],
    [0.03, 0.094],
    [-0.03, 0.094],
];

/// The profile of the long grip, swelling in its middle.
const GREAT_GRIP: &[[f32; 2]] = &[
    [0.0, 0.014],
    [0.06, 0.016],
    [0.12, 0.0155],
    [0.19, 0.0165],
    [0.25, 0.0135],
];

/// A two-handed greatsword: a heavy pommel, a long grip with a middle ring, a wide guard and a
/// broad blade over a ricasso with parrying lugs.
#[rustfmt::skip]
pub(super) const GREATSWORD: &[Part] = &[
    Part::Lathe(
        up(-0.2), &[[0.0, 0.0], [0.008, 0.02], [0.026, 0.027], [0.044, 0.02], [0.052, 0.014]], Turn::soft(12),
        TRIM,
    ),
    Part::Lathe(up(-0.152), GREAT_GRIP, Turn::soft(10), LEATHER),
    Part::Lathe(up(-0.155), &[[0.0, 0.017], [0.007, 0.017]], Turn::round(10), TRIM),
    Part::Lathe(up(-0.035), &[[0.0, 0.018], [0.007, 0.018]], Turn::round(10), TRIM),
    Part::Lathe(up(0.086), &[[0.0, 0.017], [0.008, 0.017]], Turn::round(10), TRIM),
    Part::Slab(FLAT, GREAT_GUARD, Cut::plate(0.026, 0.007), TRIM),
    Part::Blade(FLAT, GREAT_BLADE, Edge::TWO, HEAD),
];

/// The tables of this file.
#[cfg(test)]
pub(super) const TABLES: [&[Part]; 3] = [KNIFE, SWORD, GREATSWORD];
