//! The hall, behind the door: the console under the window that looks to the landing pad, two
//! lockers, a seat by the door and the map display on the wall. The galley, the table and the grow
//! rack are in [`super::galley`].

use bevy::prelude::*;

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{BEVEL, DARK, HULL, PANEL, SEAT, TRIM};

/// The console against the back wall: two pedestals, the desk and the riser of its screen.
const CONSOLE: [Piece; 4] = [
    ([0.2, 0.0, -4.2], [0.6, 0.9, -3.6], DARK),
    ([1.6, 0.0, -4.2], [2.0, 0.9, -3.6], DARK),
    ([0.1, 0.9, -4.25], [2.1, 0.98, -3.45], TRIM),
    ([0.3, 0.98, -4.25], [1.9, 1.08, -4.05], DARK),
];

/// The two lockers against the back wall, each with its door panel.
const LOCKERS: [Piece; 4] = [
    ([-2.2, 0.0, -4.25], [-1.52, 2.0, -3.7], HULL),
    ([-1.48, 0.0, -4.25], [-0.8, 2.0, -3.7], HULL),
    ([-2.12, 0.1, -3.7], [-1.6, 1.9, -3.68], BEVEL),
    ([-1.4, 0.1, -3.7], [-0.88, 1.9, -3.68], BEVEL),
];

/// The seat by the door on its two ends, the mat inside the door and the frame of the map display.
const REST: [Piece; 5] = [
    ([-2.0, 0.4, 3.65], [-0.2, 0.48, 4.2], SEAT),
    ([-2.0, 0.0, 3.7], [-1.92, 0.4, 4.2], DARK),
    ([-0.28, 0.0, 3.7], [-0.2, 0.4, 4.2], DARK),
    ([0.9, 0.0, 3.2], [2.1, 0.015, 4.2], DARK),
    ([-2.3, 1.1, 1.3], [-2.26, 2.1, 2.9], DARK),
];

/// The lit screens of the hall, each between two corners: the screen of the console, the chart on
/// its desk and the map display on the wall.
const SCREENS: [([f32; 3], [f32; 3]); 3] = [
    ([0.4, 1.0, -4.05], [1.8, 1.07, -4.03]),
    ([0.5, 0.98, -3.95], [1.7, 0.995, -3.6]),
    ([-2.26, 1.2, 1.4], [-2.24, 2.0, 2.8]),
];

/// Draws the furniture of the hall with its screens and the stool at the console.
pub fn build(draft: &mut Draft) {
    furnish(draft, &CONSOLE);
    furnish(draft, &LOCKERS);
    furnish(draft, &REST);
    draft.furnish(|soup| soup.drum(Vec3::new(1.1, 0.0, -2.9), 0.22, 0.5, PANEL));
    for (lo, hi) in SCREENS {
        draft.light(Glow::Screen, Vec3::from(lo), Vec3::from(hi));
    }
}
