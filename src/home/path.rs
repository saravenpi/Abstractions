//! The path: flat slabs from the foot of the ramp, round the east end of the habitat and north to
//! the landing pad.

use bevy::prelude::*;

use super::draft::Draft;
use super::paint::DECK;
use super::tune::Spot;
use super::yard::plinth;

/// Length and width of a slab in metres.
const SLAB: Vec2 = Vec2::new(1.1, 0.8);

/// Distance in metres between the centres of two slabs.
const PACE: f32 = 1.7;

/// The corners of the path, east and south of the base centre: past the foot of the ramp, the turn
/// beyond the east end of the habitat, the turn level with the pad, and the edge of the pad.
pub const WAY: [Vec2; 4] = [
    Vec2::new(-10.5, 20.4),
    Vec2::new(-2.5, 20.4),
    Vec2::new(-2.5, -14.0),
    Vec2::new(8.6, -14.0),
];

/// Adds slabs from `from` up to, but not on, `to`.
fn run(draft: &mut Draft, from: Vec2, to: Vec2) {
    let way = to - from;
    let count = (way.length() / PACE).round().max(1.0) as u32;
    let yaw = (-way.y).atan2(way.x);
    for k in 0..count {
        let at = from + way * (k as f32 / count as f32);
        plinth(draft, Spot { at, yaw }, SLAB * 0.5, DECK);
    }
}

/// Draws the path along its corners.
pub fn build(draft: &mut Draft) {
    for pair in WAY.windows(2) {
        run(draft, pair[0], pair[1]);
    }
}
