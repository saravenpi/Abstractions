//! The models of the armour pieces: mineral plate in its tone and its light tone, with a trim that
//! glows on shielded Aegis pieces.

use super::lit;
use crate::craft::armor::ArmorSlot;
use crate::craft::gun::mesh::{Paint, Piece, Tri, lay};
use crate::craft::matter::Mineral;
use crate::craft::pack::tune::STONE_TONES;

/// The tone of the mineral.
const BASE: Paint = Paint::Own(0);

/// The light tone of the mineral.
const HI: Paint = Paint::Own(1);

/// The trim: the light tone, or the glow of a shield.
const TRIM: Paint = Paint::Own(2);

/// A helmet with a visor and a crest.
const HEAD: &[Piece] = &[
    Piece::Box([-0.20, -0.14, -0.18], [0.20, 0.22, 0.18], BASE),
    Piece::Box([-0.14, 0.02, 0.15], [0.14, 0.12, 0.21], TRIM),
    Piece::Box([-0.04, 0.18, -0.16], [0.04, 0.27, 0.16], TRIM),
];

/// A breastplate with two pauldrons and a plaque.
const CHEST: &[Piece] = &[
    Piece::Box([-0.22, -0.24, -0.13], [0.22, 0.22, 0.13], BASE),
    Piece::Box([-0.32, 0.06, -0.14], [-0.18, 0.24, 0.14], HI),
    Piece::Box([0.18, 0.06, -0.14], [0.32, 0.24, 0.14], HI),
    Piece::Box([-0.08, -0.04, 0.11], [0.08, 0.12, 0.16], TRIM),
];

/// A belt over two greaves, each with a knee plate.
const LEGS: &[Piece] = &[
    Piece::Box([-0.22, 0.12, -0.13], [0.22, 0.24, 0.13], HI),
    Piece::Box([-0.20, -0.26, -0.11], [-0.03, 0.14, 0.11], BASE),
    Piece::Box([0.03, -0.26, -0.11], [0.20, 0.14, 0.11], BASE),
    Piece::Box([-0.17, -0.10, 0.09], [-0.06, 0.00, 0.14], TRIM),
    Piece::Box([0.06, -0.10, 0.09], [0.17, 0.00, 0.14], TRIM),
];

/// Two boots with their soles and cuffs.
const BOOTS: &[Piece] = &[
    Piece::Box([-0.22, -0.22, -0.12], [-0.04, 0.10, 0.10], BASE),
    Piece::Box([0.04, -0.22, -0.12], [0.22, 0.10, 0.10], BASE),
    Piece::Box([-0.22, -0.24, -0.12], [-0.04, -0.10, 0.20], HI),
    Piece::Box([0.04, -0.24, -0.12], [0.22, -0.10, 0.20], HI),
    Piece::Box([-0.23, 0.04, -0.13], [-0.03, 0.11, 0.11], TRIM),
    Piece::Box([0.03, 0.04, -0.13], [0.23, 0.11, 0.11], TRIM),
];

/// Builds 3D geometry for mineral plate and shielded Aegis armor pieces.
pub(super) fn armor_tris(slot: ArmorSlot, mineral: Mineral, shielded: bool) -> Vec<Tri> {
    let base = STONE_TONES[mineral as usize];
    let hi = lit(base, 1.24, 0.06);
    let trim = if shielded { [0.22, 0.85, 1.0] } else { hi };
    let pieces = match slot {
        ArmorSlot::Head => HEAD,
        ArmorSlot::Chest => CHEST,
        ArmorSlot::Legs => LEGS,
        ArmorSlot::Boots => BOOTS,
    };
    let mut out = Vec::with_capacity(64);
    lay(&mut out, pieces, &[base, hi, trim]);
    out
}
