//! The long shafts: the glaive, the spear and the javelin.

use super::super::{Edge, Part, Turn};
use super::{CORD, FLAT, HAFT, HEAD, LEATHER, TRIM, up};

/// The profile of a butt cap that ends in a short spike.
const BUTT: &[[f32; 2]] = &[[0.0, 0.0], [0.03, 0.012], [0.034, 0.018], [0.07, 0.018]];

/// The profile of a socket: a cone that widens down onto the shaft, with a rolled lip.
const SOCKET: &[[f32; 2]] = &[[0.0, 0.021], [0.006, 0.0225], [0.012, 0.02], [0.1, 0.012]];

/// The profile of a wrap of leather round a shaft of 15 mm.
const WRAP: &[[f32; 2]] = &[
    [0.0, 0.015],
    [0.004, 0.0172],
    [0.146, 0.0172],
    [0.15, 0.015],
];

/// The blade of the glaive: a thick back and a long curved edge that sweeps up to the point.
const GLAIVE_BLADE: &[[f32; 4]] = &[
    [1.03, -0.012, 0.03, 0.009],
    [1.10, -0.016, 0.055, 0.009],
    [1.2, -0.018, 0.066, 0.008],
    [1.28, -0.012, 0.062, 0.006],
    [1.33, 0.004, 0.048, 0.004],
    [1.362, 0.03, 0.034, 0.001],
];

/// The hook on the back of the glaive, pointing away from the edge.
const HOOK: &[[f32; 4]] = &[
    [0.0, -0.014, 0.03, 0.007],
    [0.03, 0.0, 0.03, 0.005],
    [0.055, 0.026, 0.03, 0.001],
];

/// The plane of the hook: along -X from the back of the blade, across +Y.
const BACK: [[f32; 3]; 3] = [[-0.014, 1.12, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]];

/// A glaive: a long haft with two leather wraps and a butt spike, and a single-edged blade with a
/// hook on its back, set in a socket.
#[rustfmt::skip]
pub(super) const GLAIVE: &[Part] = &[
    Part::Lathe(up(-0.15), &[[0.0, 0.015], [1.19, 0.015]], Turn::round(10), HAFT),
    Part::Lathe(up(-0.21), BUTT, Turn::round(10), TRIM),
    Part::Lathe(up(-0.06), WRAP, Turn::round(10), LEATHER),
    Part::Lathe(up(0.42), WRAP, Turn::round(10), LEATHER),
    Part::Lathe(up(0.95), SOCKET, Turn::round(10), TRIM),
    Part::Block([-0.004, 0.86, -0.0175], [0.004, 0.96, 0.0175], 0.001, TRIM),
    Part::Blade(FLAT, GLAIVE_BLADE, Edge::ONE, HEAD),
    Part::Blade(BACK, HOOK, Edge::TWO, HEAD),
];

/// The head of the spear: a broad leaf with two edges.
const SPEAR_HEAD: &[[f32; 4]] = &[
    [1.2, -0.009, 0.009, 0.014],
    [1.245, -0.032, 0.032, 0.012],
    [1.29, -0.034, 0.034, 0.01],
    [1.35, -0.016, 0.016, 0.006],
    [1.384, 0.0, 0.0, 0.001],
];

/// The profile of a lashing: a few turns of cord.
const LASH: &[[f32; 2]] = &[
    [0.0, 0.0135],
    [0.004, 0.0165],
    [0.012, 0.0165],
    [0.016, 0.0145],
    [0.02, 0.0165],
    [0.028, 0.0165],
    [0.032, 0.0145],
    [0.036, 0.0165],
    [0.044, 0.0165],
    [0.048, 0.0135],
];

/// The crossbar under the head of the spear, which stops it going too deep.
const WINGS: &[[f32; 4]] = &[
    [1.15, -0.008, 0.008, 0.008],
    [1.168, -0.045, 0.045, 0.005],
    [1.182, -0.008, 0.008, 0.008],
];

/// A spear: a long shaft with a leather wrap and a butt cap, and a leaf head over two wings, set
/// in a socket and lashed.
#[rustfmt::skip]
pub(super) const SPEAR: &[Part] = &[
    Part::Lathe(up(-0.13), &[[0.0, 0.013], [1.3, 0.013]], Turn::round(10), HAFT),
    Part::Lathe(up(-0.17), &[[0.0, 0.0], [0.02, 0.012], [0.024, 0.0165], [0.05, 0.0165]], Turn::round(10), TRIM),
    Part::Lathe(up(-0.05), &[[0.0, 0.013], [0.004, 0.0152], [0.136, 0.0152], [0.14, 0.013]], Turn::round(10), LEATHER),
    Part::Lathe(up(1.04), LASH, Turn::soft(10), CORD),
    Part::Lathe(up(1.1), &[[0.0, 0.0185], [0.006, 0.02], [0.012, 0.0175], [0.11, 0.011]], Turn::round(10), TRIM),
    Part::Blade(FLAT, WINGS, Edge::TWO, TRIM),
    Part::Blade(FLAT, SPEAR_HEAD, Edge::TWO, HEAD),
];

/// The head of the javelin: small and barbed.
const JAVELIN_HEAD: &[[f32; 4]] = &[
    [1.095, -0.022, 0.022, 0.003],
    [1.125, -0.016, 0.016, 0.009],
    [1.19, -0.007, 0.007, 0.006],
    [1.224, 0.0, 0.0, 0.001],
];

/// The profile of the shaft of the javelin: slim, thickest ahead of the hand.
const DART: &[[f32; 2]] = &[[0.0, 0.007], [0.2, 0.0105], [0.75, 0.0105], [1.25, 0.0075]];

/// A javelin: a slim tapered shaft with a cord grip at its balance and a weighted butt, and a
/// small barbed head.
#[rustfmt::skip]
pub(super) const JAVELIN: &[Part] = &[
    Part::Lathe(up(-0.11), DART, Turn::round(8), HAFT),
    Part::Lathe(up(-0.15), &[[0.0, 0.004], [0.01, 0.012], [0.035, 0.013], [0.05, 0.008]], Turn::soft(8), TRIM),
    Part::Lathe(up(-0.04), LASH, Turn::soft(8), CORD),
    Part::Lathe(up(0.01), LASH, Turn::soft(8), CORD),
    Part::Lathe(up(1.06), &[[0.0, 0.0085], [0.004, 0.0115], [0.03, 0.0115], [0.07, 0.007]], Turn::round(8), TRIM),
    Part::Blade(FLAT, JAVELIN_HEAD, Edge::TWO, HEAD),
];

/// The tables of this file.
#[cfg(test)]
pub(super) const TABLES: [&[Part]; 3] = [GLAIVE, SPEAR, JAVELIN];
