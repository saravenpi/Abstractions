//! The rest corner of the repair bay, by the front wall: the couch the robot rests and charges on with a
//! folded blanket, the charging panel, a shelf of keepsakes over it, a side table with a reading lamp, a
//! rug and a potted plant.

use bevy::prelude::*;

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{CLOTH, CRATE, DARK, HATCH, LEAF, PANEL, SEAT, SOIL, TRIM};

/// The couch, its cushion, pillow and folded blanket, the charging panel on the wall, the side table,
/// the shelf over the couch with what it keeps, and the rug before the couch.
const REST: [Piece; 11] = [
    ([5.75, 0.0, 2.2], [6.75, 0.42, 4.2], DARK),
    ([5.8, 0.42, 2.25], [6.7, 0.54, 4.15], SEAT),
    ([5.9, 0.54, 3.7], [6.6, 0.64, 4.1], HATCH),
    ([5.85, 0.54, 2.3], [6.65, 0.6, 2.9], CLOTH),
    ([5.8, 0.75, 4.17], [6.7, 1.7, 4.25], PANEL),
    ([5.2, 0.0, 3.6], [5.65, 0.5, 4.15], TRIM),
    ([6.45, 1.85, 2.3], [6.75, 1.89, 3.6], TRIM),
    ([6.5, 1.89, 2.4], [6.7, 2.1, 2.55], CRATE),
    ([6.5, 1.89, 2.6], [6.7, 2.05, 2.7], CLOTH),
    ([6.52, 1.89, 3.1], [6.68, 1.99, 3.4], HATCH),
    ([4.6, 0.0, 2.4], [5.6, 0.008, 3.9], CLOTH),
];

/// Where the plant stands on the floor, right and back of the centre of the habitat, and the radius
/// and height in metres of its pot.
const PLANT: (Vec2, f32, f32) = (Vec2::new(4.75, 3.92), 0.16, 0.32);

/// Adds the reading lamp on the side table: its stem and its lit shade.
fn lamp(draft: &mut Draft) {
    let foot = Vec3::new(5.42, 0.5, 3.88);
    draft.furnish(|soup| soup.beam(foot, foot + Vec3::Y * 0.4, 0.015, DARK));
    draft.light(
        Glow::Dock,
        foot + Vec3::new(-0.09, 0.4, -0.09),
        foot + Vec3::new(0.09, 0.5, 0.09),
    );
}

/// Adds the potted plant: the pot, its soil and five leaves that fan out of it.
fn plant(draft: &mut Draft) {
    let (at, radius, height) = PLANT;
    let foot = Vec3::new(at.x, 0.0, at.y);
    let top = foot + Vec3::Y * height;
    draft.furnish(|soup| {
        soup.drum(foot, radius, height, TRIM);
        soup.drum(top, radius * 0.85, 0.01, SOIL);
        for k in 0..5 {
            let way = Vec2::from_angle(k as f32 * 1.256);
            let tip = top + Vec3::new(way.x * 0.22, 0.35 + 0.05 * k as f32, way.y * 0.22);
            soup.beam(top, tip, 0.03, LEAF);
        }
    });
}

/// Draws the rest corner.
pub fn build(draft: &mut Draft) {
    furnish(draft, &REST);
    lamp(draft);
    plant(draft);
}
