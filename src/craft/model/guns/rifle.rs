//! The bolt rifle: a walnut stock with a comb, a pistol wrist and a long fore end under two brass
//! bands, a round receiver that carries the bolt and its turned-down handle, a tapered barrel with
//! a crowned muzzle, a magazine floor plate, a leaf rear sight and a crystal bead on a ramp.

use super::super::{Bore, Cut, Part, Rough, Turn};
use super::{BORE, BRASS, GLASS, IRON, METAL, WOOD, side};

/// The stock seen from the side, from the fore end tip along the belly to the toe, up the butt
/// and back along the comb.
const STOCK: &[[f32; 2]] = &[
    [-0.32, -0.020],
    [-0.10, -0.034],
    [0.0, -0.040],
    [0.10, -0.040],
    [0.135, -0.072],
    [0.16, -0.085],
    [0.185, -0.070],
    [0.22, -0.062],
    [0.385, -0.105],
    [0.385, 0.012],
    [0.30, 0.018],
    [0.21, 0.016],
    [0.175, -0.002],
    [0.13, 0.002],
    [0.10, 0.024],
    [-0.32, 0.020],
];

/// The ramp of the front sight.
const RAMP: &[[f32; 2]] = &[
    [-0.47, 0.052],
    [-0.425, 0.052],
    [-0.443, 0.07],
    [-0.456, 0.07],
];

/// The handle of the bolt, out and down to its knob.
const HANDLE: &[[f32; 3]] = &[
    [0.012, 0.04, 0.12],
    [0.04, 0.03, 0.125],
    [0.058, 0.008, 0.135],
];

/// The trigger guard.
const GUARD: &[[f32; 3]] = &[
    [0.0, -0.04, 0.02],
    [0.0, -0.058, 0.03],
    [0.0, -0.066, 0.06],
    [0.0, -0.06, 0.09],
    [0.0, -0.042, 0.105],
];

/// The trigger.
const TRIGGER: &[[f32; 3]] = &[
    [0.0, -0.04, 0.07],
    [0.0, -0.052, 0.066],
    [0.0, -0.06, 0.072],
];

/// The line of the bore, from the breech forward.
const AIM: [[f32; 3]; 2] = [[0.0, 0.042, 0.09], [0.0, 0.0, -1.0]];

/// A long four-round bolt-action rifle.
#[rustfmt::skip]
pub(super) const RIFLE: &[Part] = &[
    Part::Slab(side(0.0), STOCK, Cut::plate(0.046, 0.012), WOOD),
    Part::Block([-0.023, -0.107, 0.385], [0.023, 0.014, 0.397], 0.005, BRASS),
    Part::Lathe(
        AIM,
        &[
            [0.0, 0.0195], [0.10, 0.0195], [0.105, 0.017], [0.50, 0.0125], [0.553, 0.0125], [0.555, 0.015],
            [0.57, 0.015],
        ],
        Turn::round(16), METAL,
    ),
    Part::Lathe([[0.0, 0.042, -0.4795], [0.0, 0.0, -1.0]], &[[0.0, 0.008], [0.001, 0.008]], Turn::round(12), BORE),
    Part::Lathe(
        [[0.0, 0.042, 0.15], [0.0, 0.0, -1.0]], &[[0.0, 0.019], [0.003, 0.0215], [0.17, 0.0215]],
        Turn::round(14), IRON,
    ),
    Part::Lathe(
        [[0.0, 0.042, 0.185], [0.0, 0.0, -1.0]], &[[0.0, 0.009], [0.004, 0.012], [0.036, 0.012]],
        Turn::round(12), METAL,
    ),
    Part::Tube(HANDLE, &[0.0055], Bore::round(8), IRON),
    Part::Lump([0.062, 0.0, 0.137], [0.012, 0.012, 0.012], Rough { seed: 1, level: 1, rough: 0.0, smooth: true }, IRON),
    Part::Block([-0.014, -0.046, -0.06], [0.014, -0.038, 0.03], 0.003, IRON),
    Part::Tube(GUARD, &[0.0065], Bore::round(8).strap(0.4, [1.0, 0.0, 0.0]), IRON),
    Part::Tube(TRIGGER, &[0.0032, 0.0022], Bore::round(6), IRON),
    Part::Block([-0.026, -0.03, -0.185], [0.026, 0.062, -0.165], 0.012, BRASS),
    Part::Block([-0.025, -0.024, -0.325], [0.025, 0.036, -0.31], 0.01, BRASS),
    Part::Block([-0.008, 0.06, -0.02], [0.008, 0.066, 0.03], 0.002, IRON),
    Part::Block([-0.01, 0.066, 0.0], [-0.003, 0.078, 0.006], 0.001, IRON),
    Part::Block([0.003, 0.066, 0.0], [0.01, 0.078, 0.006], 0.001, IRON),
    Part::Slab(side(0.0), RAMP, Cut::plate(0.007, 0.0015), IRON),
    Part::Lump(
        [0.0, 0.074, -0.45], [0.005, 0.005, 0.005], Rough { seed: 2, level: 1, rough: 0.0, smooth: true },
        GLASS,
    ),
    Part::Lathe([[-0.024, -0.03, 0.3], [-1.0, 0.0, 0.0]], &[[0.0, 0.012], [0.002, 0.01]], Turn::round(10), BRASS),
];
