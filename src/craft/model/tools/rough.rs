//! The plain tools: the club and the pickaxe.

use super::super::{Bore, Part, Rough, Turn};
use super::{CORD, HAFT, HEAD, LEATHER, TRIM, up};

/// The profile of the club: a knob, a waist for the hand, then a long swell to a round top.
const CLUB_BODY: &[[f32; 2]] = &[
    [0.0, 0.0],
    [0.006, 0.017],
    [0.03, 0.018],
    [0.06, 0.0145],
    [0.4, 0.02],
    [0.6, 0.034],
    [0.78, 0.044],
    [0.835, 0.038],
    [0.855, 0.02],
    [0.859, 0.0],
];

/// A stone of the club as it is cut.
const fn stone(seed: u32) -> Rough {
    Rough {
        seed,
        level: 1,
        rough: 0.25,
        smooth: false,
    }
}

/// The profile of a band of cord round the head of the club.
const BAND: &[[f32; 2]] = &[[0.0, 0.03], [0.004, 0.034], [0.014, 0.035], [0.018, 0.032]];

/// A club: a turned wooden body with a leather grip, its swollen end set with stones and bound
/// with cord.
#[rustfmt::skip]
pub(super) const CLUB: &[Part] = &[
    Part::Lathe(up(-0.13), CLUB_BODY, Turn::soft(12), HAFT),
    Part::Lathe(up(-0.07), &[[0.0, 0.0148], [0.004, 0.0168], [0.126, 0.0168], [0.13, 0.016]], Turn::round(10), LEATHER),
    Part::Lathe(up(0.44), BAND, Turn::soft(12), CORD),
    Part::Lump([0.036, 0.55, 0.0], [0.022, 0.03, 0.022], stone(1), HEAD),
    Part::Lump([-0.02, 0.56, 0.032], [0.022, 0.028, 0.022], stone(2), HEAD),
    Part::Lump([-0.02, 0.545, -0.032], [0.022, 0.03, 0.022], stone(3), HEAD),
    Part::Lump([-0.042, 0.64, 0.0], [0.022, 0.03, 0.022], stone(4), HEAD),
    Part::Lump([0.022, 0.645, 0.036], [0.022, 0.028, 0.022], stone(5), HEAD),
    Part::Lump([0.022, 0.635, -0.036], [0.022, 0.03, 0.022], stone(6), HEAD),
    Part::Lump([0.0, 0.702, 0.0], [0.03, 0.02, 0.03], stone(7), HEAD),
];

/// The head of the pickaxe: an arc with a point at each end.
const PICK_HEAD: &[[f32; 3]] = &[
    [-0.23, 0.585, 0.0],
    [-0.17, 0.627, 0.0],
    [-0.09, 0.655, 0.0],
    [0.0, 0.665, 0.0],
    [0.09, 0.655, 0.0],
    [0.17, 0.627, 0.0],
    [0.23, 0.585, 0.0],
];

/// The thickness of the head of the pickaxe along its arc.
const PICK_WIDE: &[f32] = &[0.002, 0.013, 0.02, 0.026, 0.02, 0.013, 0.002];

/// A pickaxe: a haft with a leather grip, and a square arc of a head, pointed at both ends, wedged
/// in an eye.
#[rustfmt::skip]
pub(super) const PICKAXE: &[Part] = &[
    Part::Lathe(
        up(-0.13),
        &[[0.0, 0.0], [0.005, 0.018], [0.03, 0.019], [0.06, 0.0145], [0.5, 0.0155], [0.815, 0.018]],
        Turn::soft(10), HAFT,
    ),
    Part::Lathe(up(-0.07), &[[0.0, 0.0148], [0.004, 0.0168], [0.126, 0.0168], [0.13, 0.015]], Turn::round(10), LEATHER),
    Part::Tube(PICK_HEAD, PICK_WIDE, Bore::facet(4).strap(1.0, [0.0, 0.0, 1.0]), HEAD),
    Part::Block([-0.03, 0.633, -0.028], [0.03, 0.693, 0.028], 0.008, HEAD),
    Part::Lathe(up(0.615), &[[0.0, 0.018], [0.004, 0.0225], [0.016, 0.0225], [0.02, 0.019]], Turn::round(10), TRIM),
    Part::Lathe(up(0.693), &[[0.0, 0.013], [0.006, 0.013]], Turn::round(8), TRIM),
];

/// The tables of this file.
#[cfg(test)]
pub(super) const TABLES: [&[Part]; 2] = [CLUB, PICKAXE];
