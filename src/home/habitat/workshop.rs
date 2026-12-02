//! The workshop bay, left of the hall: the workbench the robot crafts at under the west window, a wall
//! of shelves with stock, crates of material and the machine that shapes it.

use bevy::prelude::*;

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::fixture::{Fitting, Fixture};
use crate::home::glow::Glow;
use crate::home::paint::{BEVEL, CRATE, DARK, HATCH, HAZARD, PANEL, TRIM, WOOD};

/// The workbench along the west wall: its top, its two ends, its shelf, the vise, a mallet and a toolbox.
const BENCH: [Piece; 7] = [
    ([-6.7, 0.84, -1.5], [-5.9, 0.92, 1.5], WOOD),
    ([-6.7, 0.0, -1.5], [-5.9, 0.84, -1.42], TRIM),
    ([-6.7, 0.0, 1.42], [-5.9, 0.84, 1.5], TRIM),
    ([-6.65, 0.25, -1.42], [-5.95, 0.31, 1.42], TRIM),
    ([-6.45, 0.92, 0.95], [-6.15, 1.1, 1.25], DARK),
    ([-6.4, 0.92, -0.6], [-6.05, 0.99, -0.48], HAZARD),
    ([-6.6, 0.92, -1.35], [-6.2, 1.12, -0.95], CRATE),
];

/// The shelves along the back wall: two sides and what is stocked on the boards.
const SHELVES: [Piece; 8] = [
    ([-6.55, 0.0, -4.25], [-6.49, 2.2, -3.75], TRIM),
    ([-3.01, 0.0, -4.25], [-2.95, 2.2, -3.75], TRIM),
    ([-6.3, 0.36, -4.2], [-5.6, 0.8, -3.8], CRATE),
    ([-5.3, 0.36, -4.2], [-4.9, 0.66, -3.85], HATCH),
    ([-3.9, 0.36, -4.2], [-3.2, 0.7, -3.8], DARK),
    ([-6.2, 0.96, -4.2], [-5.7, 1.3, -3.85], HATCH),
    ([-4.4, 0.96, -4.2], [-3.5, 1.4, -3.8], PANEL),
    ([-5.2, 1.56, -4.2], [-4.3, 1.9, -3.8], CRATE),
];

/// Height in metres of each board of the shelves above the floor.
const BOARDS: [f32; 4] = [0.3, 0.9, 1.5, 2.14];

/// The crates of material in the front corner, and the machine with its hopper beside the passage.
const STOCK: [Piece; 5] = [
    ([-6.6, 0.0, 3.3], [-5.8, 0.8, 4.1], CRATE),
    ([-6.5, 0.8, 3.4], [-6.0, 1.2, 3.9], HATCH),
    ([-5.7, 0.0, 3.5], [-5.1, 0.6, 4.1], TRIM),
    ([-3.5, 0.0, 2.9], [-2.6, 1.2, 4.1], BEVEL),
    ([-3.3, 1.2, 3.3], [-2.8, 1.5, 3.9], DARK),
];

/// Adds the boards of the shelves.
fn boards(draft: &mut Draft) {
    draft.furnish(|soup| {
        for y in BOARDS {
            soup.slab(
                Vec3::new(-6.49, y, -4.25),
                Vec3::new(-3.01, y + 0.06, -3.75),
                TRIM,
            );
        }
    });
}

/// Returns the workbench as the robot uses it: outlined and aimed at by its pieces.
pub fn fitting() -> Fitting {
    Fitting::of(Fixture::Workshop, &BENCH, &BENCH)
}

/// Draws the furniture of the workshop bay, with the lit screen of the machine.
pub fn build(draft: &mut Draft) {
    furnish(draft, &BENCH);
    furnish(draft, &SHELVES);
    boards(draft);
    furnish(draft, &STOCK);
    draft.light(
        Glow::Screen,
        Vec3::new(-3.3, 0.7, 2.87),
        Vec3::new(-2.8, 1.0, 2.9),
    );
}
