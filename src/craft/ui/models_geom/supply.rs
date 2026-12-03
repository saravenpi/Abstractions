//! The models of supplies: powders, bullets, chests, torches and the workbench.

use super::super::models::ItemPreview;
use crate::craft::gun::mesh::{Paint, Piece, Tri, lay};
use crate::craft::matter::{ChargeKind, PlaceableKind};
use crate::craft::pack::tune::STONE_TONES;

/// The colour the item gives: the dust of a powder or the tip of a bullet.
const OWN: Paint = Paint::Own(0);

/// A pouch of powder with its dust heaped on top.
const CHARGE: &[Piece] = &[
    Piece::Prism(
        [0.0, -0.20, 0.0],
        [0.0, 0.08, 0.0],
        [0.19, 0.14],
        8,
        Paint::Fixed([0.32, 0.20, 0.11]),
    ),
    Piece::Prism([0.0, 0.06, 0.0], [0.0, 0.22, 0.0], [0.12, 0.02], 8, OWN),
];

/// A brass case with a tip of its mineral.
const BULLET: &[Piece] = &[
    Piece::Prism(
        [0.0, -0.24, 0.0],
        [0.0, 0.04, 0.0],
        [0.09, 0.09],
        8,
        Paint::Fixed([0.74, 0.56, 0.16]),
    ),
    Piece::Prism([0.0, 0.04, 0.0], [0.0, 0.24, 0.0], [0.085, 0.015], 8, OWN),
];

/// A wooden chest with an iron band and a brass latch.
const CHEST: &[Piece] = &[
    Piece::Box(
        [-0.24, -0.20, -0.18],
        [0.24, 0.16, 0.18],
        Paint::Fixed([0.46, 0.27, 0.12]),
    ),
    Piece::Box(
        [-0.25, 0.02, -0.19],
        [0.25, 0.06, 0.19],
        Paint::Fixed([0.20, 0.21, 0.24]),
    ),
    Piece::Box(
        [-0.04, -0.02, 0.17],
        [0.04, 0.09, 0.22],
        Paint::Fixed([0.76, 0.58, 0.18]),
    ),
];

/// A torch: a wooden shaft and its flame.
const TORCH: &[Piece] = &[
    Piece::Prism(
        [0.0, -0.28, 0.0],
        [0.0, 0.10, 0.0],
        [0.045, 0.052],
        8,
        Paint::Fixed([0.38, 0.22, 0.10]),
    ),
    Piece::Prism(
        [0.0, 0.08, 0.0],
        [0.0, 0.29, 0.0],
        [0.085, 0.01],
        6,
        Paint::Fixed([0.98, 0.52, 0.08]),
    ),
];

/// Returns the linear RGB of the dust of the powder `charge`.
fn dust(charge: ChargeKind) -> [f32; 3] {
    match charge {
        ChargeKind::SparkPowder => [0.52, 0.56, 0.62],
        ChargeKind::BrimstonePowder => [0.92, 0.80, 0.14],
    }
}

/// Builds 3D geometry for powders, bullets, chests, and torches.
pub(super) fn supply_tris(item: ItemPreview) -> Vec<Tri> {
    let mut out = Vec::with_capacity(64);
    match item {
        ItemPreview::Charge(c) => lay(&mut out, CHARGE, &[dust(c)]),
        ItemPreview::Bullet(m) => lay(&mut out, BULLET, &[STONE_TONES[m as usize]]),
        ItemPreview::Placeable(PlaceableKind::Chest) => lay(&mut out, CHEST, &[]),
        ItemPreview::Placeable(PlaceableKind::Torch) => lay(&mut out, TORCH, &[]),
        ItemPreview::Placeable(PlaceableKind::Workbench) => {
            out.extend(
                crate::craft::chest::bench_tris()
                    .into_iter()
                    .map(|tri| Tri {
                        v: tri.v.map(|v| v * 0.5),
                        color: tri.color,
                    }),
            );
        }
        _ => {}
    }
    out
}
