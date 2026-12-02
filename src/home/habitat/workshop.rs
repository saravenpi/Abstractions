//! The workshop bay, left of the hall: the workbench the robot crafts at under the west window, with its
//! task lamp, the part on the vise, bins of parts under it, a stool and the marked work zone before it;
//! the pegboard of tools beside the window, a wall of shelves with stock, crates of material and the
//! machine that shapes it.

use bevy::prelude::*;

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::fixture::{Fitting, Fixture};
use crate::home::glow::Glow;
use crate::home::paint::{BEVEL, CRATE, DARK, EDGE, HATCH, HAZARD, PANEL, SEAT, TRIM, WOOD};
use crate::home::soup::Rgb;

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

/// The bins of parts on the shelf under the workbench, the pegboard beside the window with the saw and
/// the square that hang on it, the foot of the task lamp, and the four sides of the work zone marked on
/// the floor before the bench.
const TOOLS: [Piece; 12] = [
    ([-6.6, 0.31, -1.35], [-6.05, 0.5, -0.8], CRATE),
    ([-6.6, 0.31, -0.65], [-6.05, 0.46, -0.1], HATCH),
    ([-6.6, 0.31, 0.05], [-6.05, 0.5, 0.6], CRATE),
    ([-6.6, 0.31, 0.75], [-6.05, 0.44, 1.3], DARK),
    ([-6.75, 1.0, 1.1], [-6.72, 2.0, 2.9], BEVEL),
    ([-6.72, 1.3, 1.7], [-6.7, 1.75, 2.05], HATCH),
    ([-6.72, 1.25, 2.4], [-6.7, 1.3, 2.75], DARK),
    ([-6.6, 0.92, -0.3], [-6.45, 0.95, -0.15], DARK),
    ([-5.85, 0.0, -1.5], [-5.8, 0.004, 1.5], EDGE),
    ([-4.95, 0.0, -1.5], [-4.9, 0.004, 1.5], EDGE),
    ([-5.8, 0.0, -1.5], [-4.95, 0.004, -1.45], EDGE),
    ([-5.8, 0.0, 1.45], [-4.95, 0.004, 1.5], EDGE),
];

/// Where the head of the task lamp on the bench is lit.
const LAMP: Vec3 = Vec3::new(-6.15, 1.48, 0.15);

/// The bars of the workshop, each from one end to the other with its half width: the wrench and the
/// chisel on the pegboard, the two arms of the task lamp, and the part held in the vise.
const BARS: [([f32; 3], [f32; 3], f32, Rgb); 5] = [
    ([-6.7, 1.75, 1.3], [-6.7, 1.3, 1.4], 0.02, DARK),
    ([-6.7, 1.85, 2.55], [-6.7, 1.4, 2.55], 0.015, CRATE),
    ([-6.52, 0.95, -0.22], [-6.42, 1.45, -0.12], 0.015, DARK),
    ([-6.42, 1.45, -0.12], [-6.15, 1.48, 0.15], 0.015, DARK),
    ([-6.3, 1.12, 1.1], [-6.0, 1.18, 0.75], 0.035, HATCH),
];

/// The round things of the workshop, each from the middle of its foot with its radius and height: two
/// gears on the bench, and the stool at the bench with its seat.
const ROUND: [([f32; 3], f32, f32, Rgb); 4] = [
    ([-6.25, 0.92, 0.35], 0.09, 0.03, TRIM),
    ([-6.45, 0.92, 0.5], 0.06, 0.03, HAZARD),
    ([-5.45, 0.0, 1.0], 0.2, 0.5, DARK),
    ([-5.45, 0.5, 1.0], 0.21, 0.05, SEAT),
];

/// Adds the bars and the round things of the workshop, and the lit head of the task lamp.
fn kit(draft: &mut Draft) {
    draft.furnish(|soup| {
        for (from, to, half, rgb) in BARS {
            soup.beam(Vec3::from(from), Vec3::from(to), half, rgb);
        }
        for (foot, radius, height, rgb) in ROUND {
            soup.drum(Vec3::from(foot), radius, height, rgb);
        }
    });
    let half = Vec3::new(0.07, 0.025, 0.07);
    draft.light(Glow::Room, LAMP - half, LAMP + half);
}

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

/// Draws the furniture of the workshop bay, with the lit screen of the machine and the task lamp.
pub fn build(draft: &mut Draft) {
    furnish(draft, &BENCH);
    furnish(draft, &SHELVES);
    boards(draft);
    furnish(draft, &STOCK);
    furnish(draft, &TOOLS);
    kit(draft);
    draft.light(
        Glow::Screen,
        Vec3::new(-3.3, 0.7, 2.87),
        Vec3::new(-2.8, 1.0, 2.9),
    );
}
