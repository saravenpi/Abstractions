//! The utility and life-support side of the hall: the hydration and ration station along the repair
//! bay bulkhead, the comms transceiver on the ops console, an expedition worktable with a stool by
//! the map display, and the hydroponic tray rack beside the door.

use bevy::prelude::*;

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{BEVEL, CRATE, DARK, HATCH, HAZARD, HULL, LEAF, PANEL, SOIL, TRIM};
use crate::home::soup::Soup;

/// The hydration and ration station along the bulkhead and the comms transceiver on the ops console.
const GALLEY: [Piece; 10] = [
    ([2.75, 0.0, -3.4], [3.3, 0.86, -1.3], BEVEL),
    ([2.73, 0.0, -3.4], [2.78, 0.12, -1.3], DARK),
    ([2.7, 0.86, -3.45], [3.3, 0.92, -1.25], TRIM),
    ([2.85, 0.92, -2.2], [3.15, 0.94, -1.7], DARK),
    ([2.83, 0.92, -2.22], [3.17, 0.93, -2.19], HAZARD),
    ([2.9, 0.92, -3.35], [3.28, 1.4, -2.85], HULL),
    ([2.88, 1.0, -3.28], [2.91, 1.28, -2.92], PANEL),
    ([2.95, 1.58, -3.4], [3.3, 2.15, -1.3], HULL),
    ([2.93, 1.66, -3.3], [2.95, 1.72, -2.4], DARK),
    ([2.93, 1.66, -2.25], [2.95, 1.72, -1.4], DARK),
];

/// The comms transceiver on the ops console and the bolted briefing worktable by the map display.
const HARDWARE: [Piece; 4] = [
    ([1.75, 0.78, -4.2], [2.05, 1.1, -3.9], DARK),
    ([-0.92, 0.0, 2.08], [-0.68, 0.7, 2.32], DARK),
    ([-1.25, 0.7, 1.85], [-0.35, 0.75, 2.55], TRIM),
    ([-1.15, 0.75, 2.05], [-0.85, 0.79, 2.35], DARK),
];

/// Corners of the hydroponic tray rack beside the door and the heights of its trays.
const RACK: (Vec2, Vec2, [f32; 4]) = (
    Vec2::new(2.6, 2.7),
    Vec2::new(3.3, 4.1),
    [0.35, 0.95, 1.55, 1.86],
);

/// Adds the hydration canisters, transceiver antenna and lit dial, worktable, and industrial stool.
fn galley(draft: &mut Draft) {
    furnish(draft, &GALLEY);
    furnish(draft, &HARDWARE);
    draft.furnish(|soup| {
        soup.drum(Vec3::new(2.85, 0.92, -1.45), 0.045, 0.11, HATCH);
        soup.drum(Vec3::new(2.95, 0.92, -2.6), 0.045, 0.11, CRATE);
        soup.beam(
            Vec3::new(2.0, 1.1, -4.1),
            Vec3::new(2.0, 1.55, -4.1),
            0.01,
            TRIM,
        );
        soup.drum(Vec3::new(-0.8, 0.0, 1.45), 0.16, 0.43, DARK);
        soup.drum(Vec3::new(-0.8, 0.43, 1.45), 0.19, 0.03, TRIM);
    });
    draft.light(
        Glow::Screen,
        Vec3::new(1.8, 0.85, -3.9),
        Vec3::new(2.0, 1.02, -3.89),
    );
}

/// Adds a sealed hydroponic tray on the rack at `floor`, with nutrient substrate and crop rows.
fn planter(soup: &mut Soup, (lo, hi): (Vec2, Vec2), floor: f32, row: usize) {
    let soil = floor + 0.11;
    soup.slab(
        Vec3::new(lo.x + 0.08, floor, lo.y + 0.04),
        Vec3::new(hi.x - 0.08, soil + 0.02, hi.y - 0.04),
        BEVEL,
    );
    soup.slab(
        Vec3::new(lo.x + 0.12, floor + 0.04, lo.y + 0.08),
        Vec3::new(hi.x - 0.12, soil + 0.025, hi.y - 0.08),
        SOIL,
    );
    for k in 0..5 {
        let z = lo.y + 0.18 + 0.26 * k as f32;
        let tall = 0.18 + 0.06 * ((k + row) % 3) as f32;
        soup.slab(
            Vec3::new(lo.x + 0.21, soil + 0.02, z),
            Vec3::new(hi.x - 0.21, soil + 0.02 + tall, z + 0.18),
            LEAF,
        );
    }
}

/// Adds the hydroponic tray rack: frame uprights, nutrient supply line, trays and grow lights.
fn grow(draft: &mut Draft) {
    let (lo, hi, boards) = RACK;
    draft.furnish(|soup| {
        soup.slab(
            Vec3::new(lo.x, 0.0, lo.y),
            Vec3::new(lo.x + 0.05, 1.9, hi.y),
            TRIM,
        );
        soup.slab(
            Vec3::new(hi.x - 0.05, 0.0, lo.y),
            Vec3::new(hi.x, 1.9, hi.y),
            TRIM,
        );
        soup.beam(
            Vec3::new(hi.x - 0.06, 0.0, lo.y + 0.06),
            Vec3::new(hi.x - 0.06, 1.86, lo.y + 0.06),
            0.02,
            DARK,
        );
        for y in boards {
            let from = Vec3::new(lo.x + 0.05, y, lo.y);
            soup.slab(from, Vec3::new(hi.x - 0.05, y + 0.04, hi.y), TRIM);
        }
        for (row, y) in boards[..3].iter().enumerate() {
            planter(soup, (lo, hi), y + 0.04, row);
        }
    });
    for y in &boards[1..] {
        let from = Vec3::new(lo.x + 0.15, y - 0.02, lo.y + 0.1);
        draft.light(Glow::Dock, from, Vec3::new(hi.x - 0.15, *y, hi.y - 0.1));
    }
}

/// Draws the hydration station, comms transceiver, briefing table and hydroponic rack.
pub fn build(draft: &mut Draft) {
    galley(draft);
    grow(draft);
}
