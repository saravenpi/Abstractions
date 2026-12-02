//! The models of the tissues of animals, each a table of pieces.

use crate::craft::gun::mesh::{Paint, Piece, Tri, lay};
use crate::craft::matter::Class;

/// A flat sheet of hide.
const HIDE: &[Piece] = &[Piece::Box(
    [-0.24, -0.05, -0.20],
    [0.24, 0.05, 0.20],
    Paint::Fixed([0.56, 0.34, 0.20]),
)];

/// A long bone with a knob at each end.
const BONE: &[Piece] = &[
    Piece::Prism(
        [-0.24, -0.10, 0.0],
        [0.24, 0.10, 0.0],
        [0.05, 0.05],
        8,
        Paint::Fixed([0.88, 0.85, 0.76]),
    ),
    Piece::Box(
        [-0.28, -0.15, -0.06],
        [-0.18, -0.05, 0.06],
        Paint::Fixed([0.90, 0.87, 0.78]),
    ),
    Piece::Box(
        [0.18, 0.05, -0.06],
        [0.28, 0.15, 0.06],
        Paint::Fixed([0.90, 0.87, 0.78]),
    ),
];

/// An antler beam with one tine.
const ANTLER: &[Piece] = &[
    Piece::Prism(
        [-0.14, -0.22, 0.0],
        [0.10, 0.22, 0.0],
        [0.045, 0.025],
        6,
        Paint::Fixed([0.66, 0.56, 0.42]),
    ),
    Piece::Prism(
        [-0.04, -0.04, 0.0],
        [-0.22, 0.18, 0.06],
        [0.032, 0.012],
        6,
        Paint::Fixed([0.72, 0.62, 0.48]),
    ),
];

/// A wide shell of cuticle.
const CUTICLE: &[Piece] = &[Piece::Prism(
    [-0.22, -0.12, 0.0],
    [0.22, 0.14, 0.0],
    [0.18, 0.03],
    8,
    Paint::Fixed([0.78, 0.74, 0.70]),
)];

/// A tapered horn of keratin.
const KERATIN: &[Piece] = &[Piece::Prism(
    [-0.20, -0.16, 0.0],
    [0.22, 0.20, 0.0],
    [0.11, 0.015],
    8,
    Paint::Fixed([0.34, 0.28, 0.22]),
)];

/// A slab of woody tissue.
const TISSUE_WOOD: &[Piece] = &[Piece::Box(
    [-0.24, -0.05, -0.12],
    [0.24, 0.05, 0.12],
    Paint::Fixed([0.48, 0.32, 0.16]),
)];

/// A spire of glassy tissue.
const GLASS: &[Piece] = &[Piece::Prism(
    [0.0, -0.22, 0.0],
    [0.04, 0.28, 0.0],
    [0.12, 0.015],
    6,
    Paint::Fixed([0.76, 0.88, 0.96]),
)];

/// A drop of resin.
const RESIN: &[Piece] = &[Piece::Prism(
    [0.0, -0.18, 0.0],
    [0.0, 0.18, 0.0],
    [0.15, 0.06],
    8,
    Paint::Fixed([0.84, 0.56, 0.14]),
)];

/// A round gland.
const GLAND: &[Piece] = &[Piece::Prism(
    [0.0, -0.12, 0.0],
    [0.0, 0.12, 0.0],
    [0.16, 0.1],
    8,
    Paint::Fixed([0.72, 0.46, 0.5]),
)];

/// Builds 3D geometry for organic tissue resources.
pub(super) fn tissue_tris(class: Class) -> Vec<Tri> {
    let pieces = match class {
        Class::Hide => HIDE,
        Class::Bone => BONE,
        Class::Antler => ANTLER,
        Class::Cuticle => CUTICLE,
        Class::Keratin => KERATIN,
        Class::Wood => TISSUE_WOOD,
        Class::Glass => GLASS,
        Class::Resin => RESIN,
        Class::Gland => GLAND,
    };
    let mut out = Vec::with_capacity(40);
    lay(&mut out, pieces, &[]);
    out
}
