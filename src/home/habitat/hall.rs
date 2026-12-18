//! The hall, behind the door: the ops console under the window that looks to the landing pad, two
//! EVA lockers, an airlock donning bench by the door, and the wall-mounted tactical map display.
//! The hydration station, briefing table and hydroponic rack are in [`super::galley`].

use bevy::prelude::*;

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{BEVEL, CABLE, DARK, FLOOR, HULL, TRIM};

/// The ops console against the back wall: two pedestals, the desk at 0.78 m and the screen riser.
const CONSOLE: [Piece; 4] = [
    ([0.2, 0.0, -4.2], [0.55, 0.72, -3.6], DARK),
    ([1.65, 0.0, -4.2], [2.0, 0.72, -3.6], DARK),
    ([0.1, 0.72, -4.25], [2.1, 0.78, -3.45], TRIM),
    ([0.3, 0.78, -4.25], [1.9, 0.88, -4.05], DARK),
];

/// The two EVA lockers against the back wall, each with its door panel.
const LOCKERS: [Piece; 4] = [
    ([-2.2, 0.0, -4.25], [-1.52, 2.0, -3.7], HULL),
    ([-1.48, 0.0, -4.25], [-0.8, 2.0, -3.7], HULL),
    ([-2.12, 0.1, -3.7], [-1.6, 1.9, -3.68], BEVEL),
    ([-1.4, 0.1, -3.7], [-0.88, 1.9, -3.68], BEVEL),
];

/// The EVA donning bench by the door, the tread pad inside the airlock and the map display frame.
const REST: [Piece; 6] = [
    ([-2.0, 0.38, 3.65], [-0.2, 0.44, 4.2], TRIM),
    ([-1.96, 0.44, 3.68], [-0.24, 0.48, 4.17], CABLE),
    ([-2.0, 0.0, 3.7], [-1.92, 0.38, 4.2], DARK),
    ([-0.28, 0.0, 3.7], [-0.2, 0.38, 4.2], DARK),
    ([0.9, 0.0, 3.2], [2.1, 0.015, 4.2], FLOOR),
    ([-2.3, 1.1, 1.3], [-2.26, 2.1, 2.9], DARK),
];

/// The lit screens of the hall: the ops console display, desk chart and wall map display.
const SCREENS: [([f32; 3], [f32; 3]); 3] = [
    ([0.4, 0.8, -4.05], [1.8, 0.87, -4.03]),
    ([0.5, 0.78, -3.95], [1.7, 0.795, -3.6]),
    ([-2.26, 1.2, 1.4], [-2.24, 2.0, 2.8]),
];

/// Draws the furniture of the hall with its screens and the swivel ops seat at the console.
pub fn build(draft: &mut Draft) {
    furnish(draft, &CONSOLE);
    furnish(draft, &LOCKERS);
    furnish(draft, &REST);
    draft.furnish(|soup| {
        soup.drum(Vec3::new(1.1, 0.0, -2.9), 0.16, 0.44, DARK);
        soup.drum(Vec3::new(1.1, 0.44, -2.9), 0.22, 0.04, TRIM);
        soup.drum(Vec3::new(1.1, 0.48, -2.9), 0.2, 0.03, CABLE);
    });
    for (lo, hi) in SCREENS {
        draft.light(Glow::Screen, Vec3::from(lo), Vec3::from(hi));
    }
}
