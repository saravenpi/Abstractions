//! The workshop bay, left of the hall: the workbench the robot crafts at under the west window, and the
//! work zone marked on the floor before it. The rest of the bay is bare deck for the props of
//! `crate::home::models` to stand on.

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::fixture::{Fitting, Fixture};
use crate::home::paint::{CRATE, DARK, EDGE, HAZARD, TRIM, WOOD};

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

/// The four sides of the work zone marked on the floor before the bench.
const ZONE: [Piece; 4] = [
    ([-5.85, 0.0, -1.5], [-5.8, 0.004, 1.5], EDGE),
    ([-4.95, 0.0, -1.5], [-4.9, 0.004, 1.5], EDGE),
    ([-5.8, 0.0, -1.5], [-4.95, 0.004, -1.45], EDGE),
    ([-5.8, 0.0, 1.45], [-4.95, 0.004, 1.5], EDGE),
];

/// Returns the workbench as the robot uses it: outlined and aimed at by its pieces.
pub fn fitting() -> Fitting {
    Fitting::of(Fixture::Workshop, &BENCH, &BENCH)
}

/// Draws the workbench and its work zone.
pub fn build(draft: &mut Draft) {
    furnish(draft, &BENCH);
    furnish(draft, &ZONE);
}
