//! The launcher: a fat tube of the barrel's metal under three iron bands, a flared venturi behind,
//! an accent ring round the mouth, a grip with its trigger under a housing, a fore grip, a
//! shoulder rest, and a boxed glass sight on a top plate.

use super::super::{Bore, Cut, Part, Turn};
use super::{ACCENT, BORE, FRAME, GLASS, GRIP, IRON, METAL, PLATE, side};

/// The line of the tube, from its back forward.
const fn bore(z: f32) -> [[f32; 3]; 2] {
    [[0.0, 0.05, z], [0.0, 0.0, -1.0]]
}

/// The profile of a band round the tube.
const BAND: &[[f32; 2]] = &[[0.0, 0.0475], [0.02, 0.0475]];

/// The grip seen from the side.
const HANDLE: &[[f32; 2]] = &[
    [0.0, 0.006],
    [0.05, 0.006],
    [0.062, -0.09],
    [0.03, -0.095],
    [0.012, -0.05],
];

/// The fore grip seen from the side.
const FORE: &[[f32; 2]] = &[
    [-0.155, 0.006],
    [-0.105, 0.006],
    [-0.11, -0.085],
    [-0.15, -0.085],
];

/// The shoulder rest seen from the side.
const REST: &[[f32; 2]] = &[[0.16, 0.008], [0.27, 0.008], [0.28, -0.05], [0.2, -0.06]];

/// The trigger guard.
const GUARD: &[[f32; 3]] = &[
    [0.0, -0.01, -0.055],
    [0.0, -0.045, -0.05],
    [0.0, -0.055, -0.02],
    [0.0, -0.045, 0.006],
];

/// The trigger.
const TRIGGER: &[[f32; 3]] = &[
    [0.0, -0.01, -0.02],
    [0.0, -0.026, -0.024],
    [0.0, -0.038, -0.018],
];

/// A shoulder tube that lobs a shell.
#[rustfmt::skip]
pub(super) const LAUNCHER: &[Part] = &[
    Part::Lathe(bore(0.3), &[[0.0, 0.045], [0.74, 0.045]], Turn::round(18), METAL),
    Part::Lathe(bore(0.22), BAND, Turn::round(18), IRON),
    Part::Lathe(bore(-0.08), BAND, Turn::round(18), IRON),
    Part::Lathe(bore(-0.3), BAND, Turn::round(18), IRON),
    Part::Lathe(bore(0.27), &[[0.0, 0.0465], [0.012, 0.0465]], Turn::round(18), ACCENT),
    Part::Lathe(bore(0.36), &[[0.0, 0.06], [0.01, 0.062], [0.06, 0.046]], Turn::soft(18), FRAME),
    Part::Lathe([[0.0, 0.05, 0.3605], [0.0, 0.0, 1.0]], &[[0.0, 0.05], [0.001, 0.05]], Turn::round(16), BORE),
    Part::Lathe(bore(-0.43), &[[0.0, 0.046], [0.004, 0.053], [0.036, 0.053], [0.04, 0.049]], Turn::round(18), ACCENT),
    Part::Lathe(bore(-0.4695), &[[0.0, 0.04], [0.001, 0.04]], Turn::round(16), BORE),
    Part::Block([-0.016, -0.012, -0.06], [0.016, 0.008, 0.07], 0.004, FRAME),
    Part::Slab(side(0.0), HANDLE, Cut::plate(0.03, 0.008), GRIP),
    Part::Tube(GUARD, &[0.006], Bore::round(8).strap(0.4, [1.0, 0.0, 0.0]), FRAME),
    Part::Tube(TRIGGER, &[0.003, 0.002], Bore::round(6), IRON),
    Part::Slab(side(0.0), FORE, Cut::plate(0.028, 0.007), GRIP),
    Part::Slab(side(0.0), REST, Cut::plate(0.05, 0.01), FRAME),
    Part::Block([-0.026, -0.064, 0.2], [0.026, -0.052, 0.285], 0.004, GRIP),
    Part::Block([-0.03, 0.09, -0.1], [0.03, 0.098, 0.15], 0.003, PLATE),
    Part::Block([-0.014, 0.098, -0.075], [0.014, 0.136, -0.025], 0.004, FRAME),
    Part::Block([-0.0105, 0.103, -0.0765], [0.0105, 0.131, -0.0235], 0.0, GLASS),
    Part::Block([-0.003, 0.098, 0.1], [0.003, 0.122, 0.108], 0.001, IRON),
];
