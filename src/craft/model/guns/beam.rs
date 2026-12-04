//! The charge beam: a plated body round a crystal cell of the barrel's stone, a dark stock and
//! grip, a long emitter ringed by three brass coils and fed by a conduit, a focusing crystal at
//! its tip, and a short scope.

use super::super::{Bore, Cut, Part, Turn};
use super::{ACCENT, BRASS, CELL, FRAME, GLASS, GRIP, IRON, PLATE, side};

/// The body seen from the side.
const BODY: &[[f32; 2]] = &[
    [-0.17, -0.035],
    [-0.19, 0.0],
    [-0.17, 0.055],
    [0.08, 0.062],
    [0.14, 0.045],
    [0.14, -0.03],
    [0.06, -0.042],
];

/// The stock seen from the side.
const STOCK: &[[f32; 2]] = &[
    [0.14, 0.035],
    [0.33, 0.03],
    [0.36, 0.015],
    [0.36, -0.09],
    [0.33, -0.09],
    [0.22, -0.03],
    [0.14, -0.025],
];

/// The grip seen from the side.
const HANDLE: &[[f32; 2]] = &[
    [0.015, -0.04],
    [0.055, -0.04],
    [0.085, -0.135],
    [0.05, -0.14],
    [0.03, -0.09],
];

/// The fore grip seen from the side.
const FORE: &[[f32; 2]] = &[
    [-0.25, 0.0],
    [-0.11, 0.0],
    [-0.12, -0.095],
    [-0.15, -0.1],
    [-0.24, -0.03],
];

/// The accent stripe.
const STRIPE: &[[f32; 2]] = &[[-0.15, 0.04], [-0.15, 0.047], [0.06, 0.052], [0.06, 0.045]];

/// The trigger guard.
const GUARD: &[[f32; 3]] = &[
    [0.0, -0.042, -0.03],
    [0.0, -0.075, -0.026],
    [0.0, -0.084, 0.004],
    [0.0, -0.076, 0.026],
];

/// The trigger.
const TRIGGER: &[[f32; 3]] = &[
    [0.0, -0.042, 0.0],
    [0.0, -0.056, -0.004],
    [0.0, -0.068, 0.002],
];

/// The conduit that feeds the coils.
const CONDUIT: &[[f32; 3]] = &[
    [0.0, 0.056, -0.15],
    [0.0, 0.058, -0.3],
    [0.0, 0.05, -0.46],
    [0.0, 0.04, -0.5],
];

/// The profile of a coil.
const COIL: &[[f32; 2]] = &[[0.0, 0.016], [0.006, 0.03], [0.024, 0.03], [0.03, 0.016]];

/// The profile of the scope: an eyepiece, a tube and a bell.
const SCOPE: &[[f32; 2]] = &[
    [0.0, 0.016],
    [0.02, 0.012],
    [0.1, 0.012],
    [0.12, 0.017],
    [0.13, 0.017],
];

/// The ring that caps an end of the cell.
const RING: &[[f32; 2]] = &[[0.0, 0.028], [0.006, 0.028]];

/// A crystal emitter charged by holding the trigger.
#[rustfmt::skip]
pub(super) const BEAM: &[Part] = &[
    Part::Slab(side(0.0), BODY, Cut::plate(0.06, 0.012), PLATE),
    Part::Slab(side(0.0306), STRIPE, Cut::plate(0.002, 0.0), ACCENT),
    Part::Slab(side(-0.0306), STRIPE, Cut::plate(0.002, 0.0), ACCENT),
    Part::Lathe([[-0.036, 0.012, 0.03], [1.0, 0.0, 0.0]], &[[0.0, 0.022], [0.072, 0.022]], Turn::facet(6), CELL),
    Part::Lathe([[-0.039, 0.012, 0.03], [1.0, 0.0, 0.0]], RING, Turn::round(12), BRASS),
    Part::Lathe([[0.033, 0.012, 0.03], [1.0, 0.0, 0.0]], RING, Turn::round(12), BRASS),
    Part::Slab(side(0.0), STOCK, Cut::plate(0.044, 0.01), FRAME),
    Part::Block([-0.023, -0.092, 0.36], [0.023, 0.018, 0.372], 0.006, GRIP),
    Part::Slab(side(0.0), HANDLE, Cut::plate(0.032, 0.008), GRIP),
    Part::Tube(GUARD, &[0.006], Bore::round(8).strap(0.4, [1.0, 0.0, 0.0]), FRAME),
    Part::Tube(TRIGGER, &[0.003, 0.002], Bore::round(6), IRON),
    Part::Slab(side(0.0), FORE, Cut::plate(0.03, 0.008), FRAME),
    Part::Lathe(
        [[0.0, 0.02, -0.17], [0.0, 0.0, -1.0]],
        &[[0.0, 0.022], [0.02, 0.022], [0.022, 0.013], [0.33, 0.013], [0.334, 0.022], [0.35, 0.024], [0.354, 0.018]],
        Turn::round(14), IRON,
    ),
    Part::Lathe([[0.0, 0.02, -0.2], [0.0, 0.0, -1.0]], COIL, Turn::soft(14), BRASS),
    Part::Lathe([[0.0, 0.02, -0.3], [0.0, 0.0, -1.0]], COIL, Turn::soft(14), BRASS),
    Part::Lathe([[0.0, 0.02, -0.4], [0.0, 0.0, -1.0]], COIL, Turn::soft(14), BRASS),
    Part::Tube(CONDUIT, &[0.0045], Bore::round(6), FRAME),
    Part::Lathe(
        [[0.0, 0.02, -0.515], [0.0, 0.0, -1.0]], &[[0.0, 0.012], [0.035, 0.012], [0.065, 0.0]],
        Turn::facet(6), CELL,
    ),
    Part::Lathe([[0.0, 0.086, 0.06], [0.0, 0.0, -1.0]], SCOPE, Turn::round(12), IRON),
    Part::Lathe([[0.0, 0.086, -0.0695], [0.0, 0.0, -1.0]], &[[0.0, 0.014], [0.001, 0.014]], Turn::round(12), GLASS),
    Part::Lathe([[0.0, 0.086, 0.0605], [0.0, 0.0, 1.0]], &[[0.0, 0.013], [0.001, 0.013]], Turn::round(12), GLASS),
    Part::Block([-0.006, 0.06, 0.02], [0.006, 0.076, 0.034], 0.002, IRON),
    Part::Block([-0.006, 0.06, -0.05], [0.006, 0.076, -0.036], 0.002, IRON),
];
