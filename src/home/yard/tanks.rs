//! The storage tanks beside the landing pad: one of water and one of fuel, each an upright drum on a
//! plinth with a hatch, a coloured band, an outlet with its valve and a ladder.

use bevy::prelude::*;

use super::plinth;
use crate::home::draft::Draft;
use crate::home::paint::{DARK, DECK, HAZARD, PANEL, TANK, TRIM};
use crate::home::soup::Rgb;
use crate::home::tune::Spot;

/// Where each tank stands, east and south of the base centre, and the colour of its band: blue for
/// water, yellow for fuel.
const TANKS: [(Vec2, Rgb); 2] = [
    (Vec2::new(3.5, -19.5), PANEL),
    (Vec2::new(3.5, -22.5), HAZARD),
];

/// Radius and height of a tank in metres.
const SIZE: (f32, f32) = (0.9, 2.6);

/// Adds the ladder up the side of a tank: two rails and its rungs.
fn ladder(draft: &mut Draft) {
    let z = SIZE.0 + 0.05;
    draft.draw(|soup| {
        for x in [-0.2, 0.2] {
            soup.beam(Vec3::new(x, 0.0, z), Vec3::new(x, SIZE.1, z), 0.02, DARK);
        }
        for k in 1..8 {
            let y = k as f32 * 0.32;
            soup.beam(Vec3::new(-0.2, y, z), Vec3::new(0.2, y, z), 0.015, DARK);
        }
    });
}

/// Adds one tank at `at` with a band of the colour `band`.
fn tank(draft: &mut Draft, at: Vec2, band: Rgb) {
    plinth(draft, Spot { at, yaw: 0.0 }, Vec2::splat(1.2), DECK);
    let (radius, height) = SIZE;
    draft.draw(|soup| {
        soup.drum(Vec3::ZERO, radius, height, TANK);
        soup.drum(Vec3::Y * 1.2, radius + 0.03, 0.14, band);
        soup.drum(Vec3::Y * height, 0.35, 0.2, TRIM);
        let outlet = Vec3::new(radius, 0.4, 0.0);
        soup.beam(outlet, outlet + Vec3::X * 0.3, 0.06, DARK);
        let valve = outlet + Vec3::new(0.2, 0.06, 0.0);
        soup.slab(valve - Vec3::splat(0.07), valve + Vec3::splat(0.07), HAZARD);
    });
    ladder(draft);
}

/// Draws the two tanks.
pub fn build(draft: &mut Draft) {
    for (at, band) in TANKS {
        tank(draft, at, band);
    }
}
