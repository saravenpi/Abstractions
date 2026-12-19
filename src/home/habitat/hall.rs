//! The hall, behind the door: the ops console under the window that looks to the landing pad, with its
//! two lit screens. The props of `crate::home::models` stand on the bare deck around it.

use bevy::prelude::*;

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{DARK, TRIM};

/// The ops console against the back wall: two pedestals, the desk at 0.78 m and the screen riser.
const CONSOLE: [Piece; 4] = [
    ([0.2, 0.0, -4.2], [0.55, 0.72, -3.6], DARK),
    ([1.65, 0.0, -4.2], [2.0, 0.72, -3.6], DARK),
    ([0.1, 0.72, -4.25], [2.1, 0.78, -3.45], TRIM),
    ([0.3, 0.78, -4.25], [1.9, 0.88, -4.05], DARK),
];

/// The lit screens of the hall: the ops console display and the desk chart.
const SCREENS: [([f32; 3], [f32; 3]); 2] = [
    ([0.4, 0.8, -4.05], [1.8, 0.87, -4.03]),
    ([0.5, 0.78, -3.95], [1.7, 0.795, -3.6]),
];

/// Draws the ops console with its screens.
pub fn build(draft: &mut Draft) {
    furnish(draft, &CONSOLE);
    for (lo, hi) in SCREENS {
        draft.light(Glow::Screen, Vec3::from(lo), Vec3::from(hi));
    }
}
