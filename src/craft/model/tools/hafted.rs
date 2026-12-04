//! The heavy heads on a haft: the axe, the hammer and the maul.

use super::super::{Edge, Part, Turn};
use super::{CORD, FLAT, HAFT, HEAD, LEATHER, TRIM, up};

/// The profile of a haft for one hand: a knob at the butt, a waist for the hand, thicker at the eye.
const HANDLE: &[[f32; 2]] = &[
    [0.0, 0.0],
    [0.005, 0.018],
    [0.03, 0.019],
    [0.06, 0.0145],
    [0.5, 0.0155],
    [0.73, 0.017],
    [0.74, 0.012],
];

/// The profile of a lashing under a head.
const LASH: &[[f32; 2]] = &[
    [0.0, 0.0155],
    [0.004, 0.02],
    [0.012, 0.02],
    [0.016, 0.0175],
    [0.02, 0.02],
    [0.028, 0.02],
    [0.032, 0.0175],
    [0.036, 0.02],
    [0.044, 0.02],
    [0.048, 0.0165],
];

/// The bit of the axe: a thick poll side, a curved edge, and a beard that hangs under it.
const BIT: &[[f32; 4]] = &[
    [0.452, 0.092, 0.118, 0.004],
    [0.49, 0.03, 0.136, 0.014],
    [0.515, -0.03, 0.142, 0.032],
    [0.55, -0.036, 0.145, 0.036],
    [0.585, -0.03, 0.14, 0.032],
    [0.608, 0.0, 0.126, 0.016],
    [0.622, 0.05, 0.11, 0.004],
];

/// A bearded axe on a haft with a leather grip, its head lashed on under a poll.
#[rustfmt::skip]
pub(super) const AXE: &[Part] = &[
    Part::Lathe(up(-0.13), HANDLE, Turn::soft(10), HAFT),
    Part::Lathe(up(-0.07), &[[0.0, 0.0148], [0.004, 0.0168], [0.126, 0.0168], [0.13, 0.015]], Turn::round(10), LEATHER),
    Part::Lathe(up(0.425), LASH, Turn::soft(10), CORD),
    Part::Blade(FLAT, BIT, Edge::ONE, HEAD),
    Part::Block([-0.058, 0.522, -0.017], [-0.03, 0.578, 0.017], 0.005, HEAD),
];

/// The profile of the face of the hammer: an eight-sided head with a chamfered striking face.
const FACE: &[[f32; 2]] = &[
    [0.0, 0.03],
    [0.05, 0.032],
    [0.056, 0.034],
    [0.072, 0.034],
    [0.078, 0.028],
];

/// The profile of the spike of the hammer: a square point.
const SPIKE: &[[f32; 2]] = &[[0.0, 0.03], [0.012, 0.024], [0.085, 0.003]];

/// A war hammer: an eight-sided face on one side of the eye, a square spike on the other.
#[rustfmt::skip]
pub(super) const HAMMER: &[Part] = &[
    Part::Lathe(
        up(-0.13),
        &[[0.0, 0.0], [0.005, 0.018], [0.03, 0.019], [0.06, 0.0145], [0.45, 0.0155], [0.655, 0.017]],
        Turn::soft(10), HAFT,
    ),
    Part::Lathe(up(-0.07), &[[0.0, 0.0148], [0.004, 0.0168], [0.126, 0.0168], [0.13, 0.015]], Turn::round(10), LEATHER),
    Part::Lathe(up(0.4), LASH, Turn::soft(10), CORD),
    Part::Block([-0.024, 0.462, -0.03], [0.024, 0.532, 0.03], 0.007, HEAD),
    Part::Lathe([[0.02, 0.497, 0.0], [1.0, 0.0, 0.0]], FACE, Turn::facet(8), HEAD),
    Part::Lathe([[-0.02, 0.497, 0.0], [-1.0, 0.0, 0.0]], SPIKE, Turn::facet(4), HEAD),
    Part::Lathe(up(0.531), &[[0.0, 0.012], [0.006, 0.012]], Turn::round(8), TRIM),
];

/// The profile of half the head of the maul, from its middle to one face: a waist, then a wide
/// eight-sided block with a banded, chamfered face.
const BLOCK: &[[f32; 2]] = &[
    [0.0, 0.048],
    [0.03, 0.048],
    [0.036, 0.056],
    [0.092, 0.058],
    [0.094, 0.062],
    [0.108, 0.062],
    [0.11, 0.056],
    [0.118, 0.048],
];

/// A maul: a long thick haft with two leather wraps and two iron langets, and a wide two-faced
/// head.
#[rustfmt::skip]
pub(super) const MAUL: &[Part] = &[
    Part::Lathe(
        up(-0.15), &[[0.0, 0.0], [0.006, 0.02], [0.04, 0.021], [0.08, 0.0165], [1.0, 0.018], [1.138, 0.019]],
        Turn::soft(10), HAFT,
    ),
    Part::Lathe(up(-0.07), &[[0.0, 0.0168], [0.004, 0.0188], [0.136, 0.0188], [0.14, 0.017]], Turn::round(10), LEATHER),
    Part::Lathe(up(0.36), &[[0.0, 0.0172], [0.004, 0.0192], [0.136, 0.0192], [0.14, 0.0175]], Turn::round(10), LEATHER),
    Part::Block([-0.005, 0.72, -0.021], [0.005, 0.89, 0.021], 0.001, TRIM),
    Part::Lathe([[0.0, 0.93, 0.0], [1.0, 0.0, 0.0]], BLOCK, Turn::facet(8), HEAD),
    Part::Lathe([[0.0, 0.93, 0.0], [-1.0, 0.0, 0.0]], BLOCK, Turn::facet(8), HEAD),
    Part::Lathe(up(0.988), &[[0.0, 0.014], [0.006, 0.014]], Turn::round(8), TRIM),
];

/// The tables of this file.
#[cfg(test)]
pub(super) const TABLES: [&[Part]; 3] = [AXE, HAMMER, MAUL];
