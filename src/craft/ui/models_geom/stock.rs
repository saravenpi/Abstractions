//! The models of raw stock: minerals and wood, each a table of pieces.

use super::lit;
use crate::craft::gun::mesh::{Paint, Piece, Tri, lay};
use crate::craft::matter::{Mineral, WoodKind};
use crate::craft::pack::tune::STONE_TONES;

/// The tone of the mineral.
const BASE: Paint = Paint::Own(0);

/// The light tone of the mineral.
const HI: Paint = Paint::Own(1);

/// A crystal: three spires on a dark foot.
const CRYSTAL: &[Piece] = &[
    Piece::Prism([0.0, -0.22, 0.0], [0.03, 0.32, 0.0], [0.14, 0.015], 6, HI),
    Piece::Prism(
        [-0.14, -0.20, 0.06],
        [-0.24, 0.16, 0.12],
        [0.10, 0.015],
        6,
        BASE,
    ),
    Piece::Prism(
        [0.14, -0.20, -0.07],
        [0.24, 0.12, -0.14],
        [0.09, 0.015],
        6,
        BASE,
    ),
    Piece::Box(
        [-0.16; 3],
        [0.16, -0.06, 0.16],
        Paint::Fixed([0.16, 0.15, 0.14]),
    ),
];

/// An ore nodule: a lump with a facet and a knob of the light tone.
const NODULE: &[Piece] = &[
    Piece::Box([-0.20, -0.18, -0.18], [0.20, 0.16, 0.18], BASE),
    Piece::Prism(
        [-0.14, -0.04, 0.12],
        [0.18, 0.24, -0.08],
        [0.14, 0.07],
        6,
        HI,
    ),
    Piece::Box([0.06, -0.12, -0.22], [0.24, 0.08, 0.06], HI),
];

/// A log: dark bark round a light core.
const LOG: &[Piece] = &[
    Piece::Prism(
        [-0.26, -0.05, 0.0],
        [0.26, 0.05, 0.0],
        [0.14, 0.14],
        8,
        Paint::Fixed([0.30, 0.16, 0.07]),
    ),
    Piece::Prism(
        [-0.265, -0.051, 0.0],
        [0.265, 0.051, 0.0],
        [0.10, 0.10],
        8,
        Paint::Fixed([0.68, 0.49, 0.28]),
    ),
];

/// A plank with a lighter top face.
const PLANK: &[Piece] = &[
    Piece::Box(
        [-0.28, -0.06, -0.14],
        [0.28, 0.06, 0.14],
        Paint::Fixed([0.58, 0.38, 0.18]),
    ),
    Piece::Box(
        [-0.26, 0.055, -0.11],
        [0.26, 0.075, 0.11],
        Paint::Fixed([0.68, 0.47, 0.24]),
    ),
];

/// A thin tapered stick.
const STICK: &[Piece] = &[Piece::Prism(
    [-0.28, -0.18, 0.0],
    [0.28, 0.22, 0.0],
    [0.036, 0.022],
    8,
    Paint::Fixed([0.46, 0.29, 0.14]),
)];

/// A black lump of charcoal with a facet.
const CHARCOAL: &[Piece] = &[
    Piece::Box(
        [-0.18, -0.14, -0.14],
        [0.18, 0.12, 0.16],
        Paint::Fixed([0.06, 0.06, 0.07]),
    ),
    Piece::Prism(
        [-0.08, -0.06, 0.10],
        [0.16, 0.20, -0.06],
        [0.11, 0.04],
        6,
        Paint::Fixed([0.10, 0.10, 0.12]),
    ),
];

/// Builds faceted crystal spires or ore nodules tinted with [`STONE_TONES`].
pub(super) fn mineral_tris(mineral: Mineral) -> Vec<Tri> {
    let base = STONE_TONES[mineral as usize];
    let crystal = matches!(
        mineral,
        Mineral::Quartz
            | Mineral::Amethyst
            | Mineral::Cryolite
            | Mineral::Ice
            | Mineral::Pyrite
            | Mineral::Obsidian
            | Mineral::Jade
            | Mineral::Corundum
            | Mineral::Moissanite
            | Mineral::Lonsdaleite
    );
    let pieces = if crystal { CRYSTAL } else { NODULE };
    let mut out = Vec::with_capacity(64);
    lay(&mut out, pieces, &[base, lit(base, 1.28, 0.08)]);
    out
}

/// Builds 3D geometry for logs, planks, sticks, and charcoal.
pub(super) fn wood_tris(kind: WoodKind) -> Vec<Tri> {
    let pieces = match kind {
        WoodKind::Log => LOG,
        WoodKind::Plank => PLANK,
        WoodKind::Stick => STICK,
        WoodKind::Charcoal => CHARCOAL,
    };
    let mut out = Vec::with_capacity(36);
    lay(&mut out, pieces, &[]);
    out
}
