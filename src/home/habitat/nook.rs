//! The crew sleep berth and EVA stowage rack in the front corner of the repair bay: a bolted metal
//! bunk frame with a dark thermal mat, a wall-mounted life-support and charging manifold, an overhead
//! stowage rail, and floor mount pads for an oxygen cylinder and crew lock bag.

use bevy::prelude::*;

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{BEVEL, CABLE, CRATE, DARK, FLOOR, PANEL, TRIM};

/// The bolted sleep bunk, life-support manifold, overhead stowage rail, floor stowage deck plate,
/// and mount pads for the crew lock bag and oxygen cylinder.
const BERTH: [Piece; 14] = [
    ([5.75, 0.0, 4.14], [6.75, 0.44, 4.2], TRIM),
    ([5.75, 0.0, 2.2], [6.75, 0.44, 2.26], TRIM),
    ([5.75, 0.36, 2.26], [6.75, 0.44, 4.14], DARK),
    ([5.82, 0.44, 2.28], [6.7, 0.52, 4.12], CABLE),
    ([5.9, 0.52, 3.74], [6.62, 0.58, 4.1], DARK),
    ([5.78, 0.72, 4.15], [6.7, 1.72, 4.25], BEVEL),
    ([5.86, 0.86, 4.12], [6.46, 1.56, 4.15], PANEL),
    ([6.42, 1.82, 2.25], [6.75, 1.88, 3.65], TRIM),
    ([6.46, 1.88, 2.35], [6.7, 2.12, 2.85], CRATE),
    ([6.48, 1.88, 3.0], [6.7, 2.04, 3.45], DARK),
    ([4.65, 0.0, 2.35], [5.55, 0.02, 3.45], FLOOR),
    ([5.18, 0.0, 3.55], [5.68, 0.04, 4.15], TRIM),
    ([4.65, 0.0, 3.62], [5.1, 0.04, 4.08], TRIM),
    ([4.66, 0.04, 3.96], [4.78, 0.88, 4.08], DARK),
];

/// Thin steel rails, brackets, oxygen clamp and feed line, with the manifold status strip.
const RAILS: [([f32; 3], [f32; 3], f32, crate::home::paint::Paint); 9] = [
    ([5.78, 0.56, 2.35], [5.78, 0.56, 3.65], 0.018, TRIM),
    ([6.58, 0.44, 4.12], [6.58, 1.66, 4.12], 0.02, TRIM),
    ([6.72, 1.66, 2.4], [6.46, 1.82, 2.4], 0.02, DARK),
    ([6.72, 1.66, 3.5], [6.46, 1.82, 3.5], 0.02, DARK),
    ([4.78, 0.72, 3.74], [5.02, 0.72, 3.74], 0.016, TRIM),
    ([5.02, 0.72, 3.74], [5.02, 0.72, 3.98], 0.016, TRIM),
    ([5.02, 0.72, 3.98], [4.78, 0.72, 3.98], 0.016, TRIM),
    ([5.2, 0.06, 3.58], [5.2, 0.06, 4.12], 0.015, DARK),
    ([5.66, 0.06, 3.58], [5.66, 0.06, 4.12], 0.015, DARK),
];

/// Adds the retention rails, life-support pipe, shelf brackets and manifold indicator strip.
fn hardware(draft: &mut Draft) {
    draft.furnish(|soup| {
        for (from, to, half, rgb) in RAILS {
            soup.beam(Vec3::from(from), Vec3::from(to), half, rgb);
        }
    });
    draft.light(
        Glow::Dock,
        Vec3::new(5.92, 1.44, 4.1),
        Vec3::new(6.4, 1.49, 4.12),
    );
}

/// Draws the expedition sleep berth and EVA stowage corner.
pub fn build(draft: &mut Draft) {
    furnish(draft, &BERTH);
    hardware(draft);
}
