//! The burst carbine: a dark receiver under light side plates with an ejection port and an accent
//! stripe, a fixed stock with a cheek plate and a pad, a curved magazine, a pistol grip, a faceted
//! hand guard with vents over an angled fore grip, a short barrel with a slotted flash hider, and
//! a top rail that carries a glass sight between two iron posts.

use super::super::{Bore, Cut, Part, Turn};
use super::{ACCENT, BORE, FRAME, GLASS, GRIP, IRON, METAL, PLATE, side};

/// The receiver seen from the side.
const RECEIVER: &[[f32; 2]] = &[
    [-0.22, -0.03],
    [-0.22, 0.05],
    [-0.20, 0.056],
    [0.09, 0.056],
    [0.105, 0.04],
    [0.105, -0.03],
    [0.06, -0.034],
    [0.0, -0.034],
];

/// A light side plate.
const SHELL: &[[f32; 2]] = &[
    [-0.18, 0.0],
    [-0.18, 0.044],
    [0.04, 0.044],
    [0.06, 0.02],
    [0.04, 0.0],
];

/// The ejection port.
const PORT: &[[f32; 2]] = &[
    [-0.08, 0.014],
    [-0.08, 0.036],
    [-0.02, 0.036],
    [-0.02, 0.014],
];

/// The accent stripe.
const STRIPE: &[[f32; 2]] = &[
    [-0.17, 0.046],
    [-0.17, 0.052],
    [-0.10, 0.052],
    [-0.10, 0.046],
];

/// The stock seen from the side.
const STOCK: &[[f32; 2]] = &[
    [0.105, 0.03],
    [0.30, 0.03],
    [0.31, 0.02],
    [0.31, -0.085],
    [0.295, -0.09],
    [0.24, -0.05],
    [0.17, -0.02],
    [0.105, -0.02],
];

/// The magazine seen from the side, curving forward as it hangs.
const MAGAZINE: &[[f32; 2]] = &[
    [-0.085, -0.03],
    [-0.025, -0.03],
    [-0.03, -0.09],
    [-0.048, -0.172],
    [-0.11, -0.16],
    [-0.098, -0.09],
];

/// The floor of the magazine.
const FLOOR: &[[f32; 2]] = &[
    [-0.045, -0.178],
    [-0.114, -0.164],
    [-0.116, -0.154],
    [-0.05, -0.167],
];

/// The pistol grip seen from the side.
const HANDLE: &[[f32; 2]] = &[
    [0.02, -0.03],
    [0.058, -0.03],
    [0.088, -0.125],
    [0.082, -0.135],
    [0.05, -0.132],
    [0.038, -0.08],
];

/// The fore grip seen from the side.
const FORE: &[[f32; 2]] = &[[-0.2, -0.03], [-0.13, -0.03], [-0.14, -0.1], [-0.175, -0.1]];

/// The rear sight.
const REAR: &[[f32; 2]] = &[[0.03, 0.066], [0.06, 0.066], [0.055, 0.088], [0.04, 0.088]];

/// The front post.
const POST: &[[f32; 2]] = &[
    [-0.335, 0.04],
    [-0.31, 0.04],
    [-0.319, 0.086],
    [-0.327, 0.086],
];

/// The trigger guard.
const GUARD: &[[f32; 3]] = &[
    [0.0, -0.034, -0.022],
    [0.0, -0.07, -0.018],
    [0.0, -0.078, 0.01],
    [0.0, -0.07, 0.03],
];

/// The trigger.
const TRIGGER: &[[f32; 3]] = &[
    [0.0, -0.034, 0.004],
    [0.0, -0.05, 0.0],
    [0.0, -0.062, 0.006],
];

/// The profile of the flash hider: two collars round two slots.
const HIDER: &[[f32; 2]] = &[
    [0.0, 0.011],
    [0.003, 0.0155],
    [0.012, 0.0155],
    [0.014, 0.012],
    [0.02, 0.012],
    [0.022, 0.0155],
    [0.035, 0.0155],
];

/// A carbine that fires three rounds a pull.
#[rustfmt::skip]
pub(super) const CARBINE: &[Part] = &[
    Part::Slab(side(0.0), RECEIVER, Cut::plate(0.056, 0.008), FRAME),
    Part::Slab(side(0.0285), SHELL, Cut::plate(0.004, 0.0015), PLATE),
    Part::Slab(side(-0.0285), SHELL, Cut::plate(0.004, 0.0015), PLATE),
    Part::Slab(side(0.0306), PORT, Cut::plate(0.002, 0.0), BORE),
    Part::Slab(side(0.0306), STRIPE, Cut::plate(0.002, 0.0), ACCENT),
    Part::Slab(side(-0.0306), STRIPE, Cut::plate(0.002, 0.0), ACCENT),
    Part::Slab(side(0.0), STOCK, Cut::plate(0.04, 0.008), FRAME),
    Part::Block([-0.022, 0.012, 0.14], [0.022, 0.035, 0.27], 0.006, PLATE),
    Part::Block([-0.022, -0.092, 0.31], [0.022, 0.032, 0.322], 0.006, GRIP),
    Part::Slab(side(0.0), MAGAZINE, Cut::plate(0.03, 0.004), IRON),
    Part::Slab(side(0.0), FLOOR, Cut::plate(0.035, 0.003), PLATE),
    Part::Slab(side(0.0), HANDLE, Cut::plate(0.032, 0.008), GRIP),
    Part::Tube(GUARD, &[0.006], Bore::round(8).strap(0.4, [1.0, 0.0, 0.0]), FRAME),
    Part::Tube(TRIGGER, &[0.003, 0.002], Bore::round(6), IRON),
    Part::Lathe(
        [[0.0, 0.02, -0.22], [0.0, 0.0, -1.0]], &[[0.0, 0.029], [0.004, 0.03], [0.12, 0.027]], Turn::facet(8),
        FRAME,
    ),
    Part::Block([0.0255, 0.012, -0.25], [0.029, 0.028, -0.238], 0.0, BORE),
    Part::Block([0.0255, 0.012, -0.28], [0.0285, 0.028, -0.268], 0.0, BORE),
    Part::Block([0.0255, 0.012, -0.31], [0.028, 0.028, -0.298], 0.0, BORE),
    Part::Block([-0.029, 0.012, -0.25], [-0.0255, 0.028, -0.238], 0.0, BORE),
    Part::Block([-0.0285, 0.012, -0.28], [-0.0255, 0.028, -0.268], 0.0, BORE),
    Part::Block([-0.028, 0.012, -0.31], [-0.0255, 0.028, -0.298], 0.0, BORE),
    Part::Lathe([[0.0, 0.02, -0.34], [0.0, 0.0, -1.0]], &[[0.0, 0.011], [0.07, 0.011]], Turn::round(12), METAL),
    Part::Lathe([[0.0, 0.02, -0.405], [0.0, 0.0, -1.0]], HIDER, Turn::round(12), IRON),
    Part::Lathe([[0.0, 0.02, -0.4395], [0.0, 0.0, -1.0]], &[[0.0, 0.007], [0.001, 0.007]], Turn::round(10), BORE),
    Part::Slab(side(0.0), FORE, Cut::plate(0.028, 0.007), FRAME),
    Part::Block([-0.009, 0.056, -0.2], [0.009, 0.066, 0.07], 0.002, IRON),
    Part::Slab(side(0.0), REAR, Cut::plate(0.014, 0.002), IRON),
    Part::Slab(side(0.0), POST, Cut::plate(0.008, 0.002), IRON),
    Part::Block([0.028, 0.03, 0.0], [0.046, 0.04, 0.022], 0.002, IRON),
    Part::Block([-0.013, 0.066, -0.065], [0.013, 0.102, -0.02], 0.004, FRAME),
    Part::Block([-0.0095, 0.071, -0.0665], [0.0095, 0.097, -0.0185], 0.0, GLASS),
];
