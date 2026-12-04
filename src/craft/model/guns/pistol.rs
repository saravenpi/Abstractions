//! The flintlock pistol: a curved walnut stock with a brass butt cap and nose cap, an octagon
//! breech running into a round barrel with a muzzle ring, a brass lock plate that carries the cock
//! with its flint, the frizzen and the pan, a ramrod in two pipes, and a trigger in a brass guard.

use super::super::{Bore, Cut, Part, Turn};
use super::{ASH, BORE, BRASS, IRON, METAL, PLATE, WOOD, side};

/// The stock seen from the side: fore end, wrist, the grip curving down to the butt.
const STOCK: &[[f32; 2]] = &[
    [-0.19, -0.006],
    [-0.19, 0.022],
    [0.045, 0.024],
    [0.075, 0.012],
    [0.105, -0.025],
    [0.135, -0.075],
    [0.158, -0.125],
    [0.165, -0.150],
    [0.150, -0.168],
    [0.125, -0.160],
    [0.110, -0.125],
    [0.092, -0.080],
    [0.070, -0.045],
    [0.040, -0.030],
    [-0.06, -0.028],
    [-0.14, -0.018],
];

/// The lock plate.
const LOCK: &[[f32; 2]] = &[
    [-0.06, 0.002],
    [-0.045, -0.012],
    [0.05, -0.014],
    [0.068, 0.0],
    [0.05, 0.018],
    [-0.045, 0.016],
];

/// The cock: a curved arm that ends in the jaws that hold the flint.
const COCK: &[[f32; 2]] = &[
    [0.035, 0.0],
    [0.05, 0.0],
    [0.052, 0.03],
    [0.04, 0.055],
    [0.022, 0.075],
    [0.004, 0.078],
    [0.002, 0.066],
    [0.02, 0.06],
    [0.032, 0.045],
    [0.036, 0.025],
];

/// The frizzen: the steel the flint strikes, standing over the pan.
const FRIZZEN: &[[f32; 2]] = &[
    [-0.035, 0.018],
    [-0.012, 0.018],
    [-0.012, 0.024],
    [-0.026, 0.026],
    [-0.03, 0.062],
    [-0.037, 0.062],
];

/// The trigger guard, from the fore end round to the grip.
const GUARD: &[[f32; 3]] = &[
    [0.0, -0.028, -0.035],
    [0.0, -0.045, -0.04],
    [0.0, -0.062, -0.03],
    [0.0, -0.068, 0.0],
    [0.0, -0.062, 0.03],
    [0.0, -0.045, 0.045],
    [0.0, -0.03, 0.05],
];

/// The trigger.
const TRIGGER: &[[f32; 3]] = &[
    [0.0, -0.03, 0.012],
    [0.0, -0.045, 0.008],
    [0.0, -0.056, 0.014],
];

/// A compact single-shot flintlock pistol.
#[rustfmt::skip]
pub(super) const PISTOL: &[Part] = &[
    Part::Slab(side(0.0), STOCK, Cut::plate(0.04, 0.008), WOOD),
    Part::Block([-0.021, -0.008, -0.196], [0.021, 0.024, -0.184], 0.003, BRASS),
    Part::Lathe([[0.0, 0.036, 0.05], [0.0, 0.0, -1.0]], &[[0.0, 0.0175], [0.11, 0.0165]], Turn::facet(8), METAL),
    Part::Lathe(
        [[0.0, 0.036, -0.06], [0.0, 0.0, -1.0]],
        &[[0.0, 0.0165], [0.003, 0.0152], [0.18, 0.0125], [0.184, 0.0148], [0.2, 0.0148]],
        Turn::round(16), METAL,
    ),
    Part::Lathe([[0.0, 0.036, -0.2595], [0.0, 0.0, -1.0]], &[[0.0, 0.0085], [0.001, 0.0085]], Turn::round(12), BORE),
    Part::Block([-0.008, 0.024, 0.05], [0.008, 0.034, 0.085], 0.002, IRON),
    Part::Slab(side(0.0215), LOCK, Cut::plate(0.005, 0.0015), BRASS),
    Part::Slab(side(0.028), COCK, Cut::plate(0.007, 0.002), IRON),
    Part::Block([0.022, 0.066, -0.006], [0.034, 0.074, 0.008], 0.001, PLATE),
    Part::Lathe([[0.0235, 0.008, 0.043], [1.0, 0.0, 0.0]], &[[0.0, 0.007], [0.009, 0.006]], Turn::round(10), IRON),
    Part::Slab(side(0.027), FRIZZEN, Cut::plate(0.009, 0.002), IRON),
    Part::Block([0.02, 0.011, -0.03], [0.035, 0.02, -0.01], 0.002, BRASS),
    Part::Tube(GUARD, &[0.0065], Bore::round(8).strap(0.4, [1.0, 0.0, 0.0]), BRASS),
    Part::Tube(TRIGGER, &[0.0032, 0.0022], Bore::round(6), IRON),
    Part::Lathe([[0.0, -0.017, -0.05], [0.0, 0.0, -1.0]], &[[0.0, 0.0042], [0.19, 0.0042]], Turn::round(8), ASH),
    Part::Lathe([[0.0, -0.017, -0.24], [0.0, 0.0, -1.0]], &[[0.0, 0.005], [0.012, 0.005]], Turn::round(8), BRASS),
    Part::Lathe([[0.0, -0.017, -0.09], [0.0, 0.0, -1.0]], &[[0.0, 0.0068], [0.016, 0.0068]], Turn::round(8), BRASS),
    Part::Lathe([[0.0, -0.017, -0.16], [0.0, 0.0, -1.0]], &[[0.0, 0.0068], [0.016, 0.0068]], Turn::round(8), BRASS),
    Part::Lathe(
        [[0.0, -0.152, 0.148], [0.0, -0.9, 0.45]],
        &[[0.0, 0.024], [0.01, 0.0265], [0.02, 0.02], [0.027, 0.0]],
        Turn::soft(12), BRASS,
    ),
    Part::Lathe([[-0.02, 0.002, 0.0], [-1.0, 0.0, 0.0]], &[[0.0, 0.007], [0.002, 0.005]], Turn::round(10), BRASS),
    Part::Block([-0.0016, 0.048, -0.25], [0.0016, 0.056, -0.238], 0.0005, BRASS),
];
