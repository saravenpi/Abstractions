//! The double shotgun: a walnut stock with a rubber pad, a rounded iron action with bright side
//! plates, a top lever and a hinge pin, two barrels side by side under a rib with a brass bead, a
//! wooden fore end, and two triggers in a brass guard.

use super::super::{Bore, Cut, Finish, Ink, Part, Rough, Skin, Turn};
use super::{BORE, BRASS, GRIP, IRON, METAL, WOOD, side};

/// The bright steel of the side plates.
const BRIGHT: Ink = Ink::Fixed(Skin {
    rgb: [0.42, 0.40, 0.38],
    finish: Finish::Metal,
});

/// The stock seen from the side.
const STOCK: &[[f32; 2]] = &[
    [0.10, 0.03],
    [0.15, 0.012],
    [0.20, 0.004],
    [0.25, 0.012],
    [0.39, 0.008],
    [0.39, -0.115],
    [0.25, -0.07],
    [0.20, -0.058],
    [0.165, -0.062],
    [0.13, -0.045],
    [0.10, -0.04],
];

/// The action seen from the side: the bar under the barrels and the standing breech behind them.
const ACTION: &[[f32; 2]] = &[
    [-0.07, -0.028],
    [-0.07, 0.03],
    [0.0, 0.03],
    [0.0, 0.064],
    [0.085, 0.064],
    [0.115, 0.034],
    [0.112, -0.04],
    [-0.04, -0.042],
];

/// A side plate.
const PLATE: &[[f32; 2]] = &[
    [-0.03, -0.02],
    [0.06, -0.025],
    [0.1, 0.0],
    [0.06, 0.03],
    [-0.03, 0.022],
];

/// The fore end seen from the side.
const FORE: &[[f32; 2]] = &[
    [-0.32, 0.012],
    [-0.32, 0.034],
    [-0.075, 0.034],
    [-0.075, -0.028],
    [-0.12, -0.03],
    [-0.28, -0.006],
];

/// The trigger guard.
const GUARD: &[[f32; 3]] = &[
    [0.0, -0.042, -0.01],
    [0.0, -0.062, 0.0],
    [0.0, -0.074, 0.04],
    [0.0, -0.068, 0.08],
    [0.0, -0.05, 0.1],
];

/// The front trigger.
const FRONT: &[[f32; 3]] = &[
    [0.005, -0.042, 0.03],
    [0.005, -0.055, 0.026],
    [0.005, -0.064, 0.032],
];

/// The back trigger.
const BACK: &[[f32; 3]] = &[
    [-0.005, -0.042, 0.055],
    [-0.005, -0.055, 0.051],
    [-0.005, -0.064, 0.057],
];

/// The profile of a barrel, from the breech to the muzzle.
const BARREL: &[[f32; 2]] = &[
    [0.0, 0.0165],
    [0.5, 0.0152],
    [0.505, 0.0162],
    [0.52, 0.0162],
];

/// The mouth of a bore.
const MOUTH: &[[f32; 2]] = &[[0.0, 0.0125], [0.001, 0.0125]];

/// A ball as it is cut.
const BALL: Rough = Rough {
    seed: 3,
    level: 1,
    rough: 0.0,
    smooth: true,
};

/// A double-barrelled shotgun.
#[rustfmt::skip]
pub(super) const SHOTGUN: &[Part] = &[
    Part::Slab(side(0.0), STOCK, Cut::plate(0.048, 0.013), WOOD),
    Part::Block([-0.024, -0.117, 0.39], [0.024, 0.01, 0.403], 0.006, GRIP),
    Part::Slab(side(0.0), ACTION, Cut::plate(0.064, 0.013), IRON),
    Part::Slab(side(0.0325), PLATE, Cut::plate(0.003, 0.001), BRIGHT),
    Part::Slab(side(-0.0325), PLATE, Cut::plate(0.003, 0.001), BRIGHT),
    Part::Lathe([[-0.0165, 0.046, 0.0], [0.0, 0.0, -1.0]], BARREL, Turn::round(14), METAL),
    Part::Lathe([[0.0165, 0.046, 0.0], [0.0, 0.0, -1.0]], BARREL, Turn::round(14), METAL),
    Part::Lathe([[-0.0165, 0.046, -0.5195], [0.0, 0.0, -1.0]], MOUTH, Turn::round(12), BORE),
    Part::Lathe([[0.0165, 0.046, -0.5195], [0.0, 0.0, -1.0]], MOUTH, Turn::round(12), BORE),
    Part::Block([-0.005, 0.057, -0.515], [0.005, 0.064, -0.005], 0.001, IRON),
    Part::Block([-0.004, 0.026, -0.5], [0.004, 0.034, -0.3], 0.001, IRON),
    Part::Slab(side(0.0), FORE, Cut::plate(0.058, 0.015), WOOD),
    Part::Block([-0.004, 0.064, 0.07], [0.012, 0.07, 0.125], 0.002, IRON),
    Part::Lump([0.012, 0.069, 0.122], [0.008, 0.005, 0.01], BALL, IRON),
    Part::Lathe([[-0.034, 0.0, -0.055], [1.0, 0.0, 0.0]], &[[0.0, 0.008], [0.068, 0.008]], Turn::round(10), BRIGHT),
    Part::Tube(GUARD, &[0.0065], Bore::round(8).strap(0.4, [1.0, 0.0, 0.0]), BRASS),
    Part::Tube(FRONT, &[0.003, 0.002], Bore::round(6), IRON),
    Part::Tube(BACK, &[0.003, 0.002], Bore::round(6), IRON),
    Part::Lump([0.0, 0.068, -0.508], [0.004, 0.004, 0.004], BALL, BRASS),
];
