//! The lived-in side of the hall: the galley along the wall of the repair bay, the radio on the desk of
//! the console, a round table with a stool by the map display, and the grow rack in the corner beside
//! the door, with its planters under their lights.

use bevy::prelude::*;

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{BEVEL, CRATE, DARK, HATCH, HULL, LEAF, PANEL, SOIL, TRIM};
use crate::home::soup::Soup;

/// The galley: the cupboard under the counter and its top, the sink, the hot plate, the water
/// dispenser, the wall cupboard over it with the seams of its doors, and the radio on the console.
const GALLEY: [Piece; 9] = [
    ([2.75, 0.0, -3.4], [3.3, 0.86, -1.3], DARK),
    ([2.7, 0.86, -3.45], [3.3, 0.92, -1.25], TRIM),
    ([2.85, 0.915, -2.2], [3.15, 0.925, -1.7], DARK),
    ([2.85, 0.92, -2.9], [3.2, 0.95, -2.4], DARK),
    ([2.95, 0.92, -3.35], [3.25, 1.35, -3.0], HULL),
    ([2.95, 1.55, -3.4], [3.3, 2.15, -1.3], BEVEL),
    ([2.94, 1.6, -2.37], [2.95, 2.1, -2.33], DARK),
    ([2.94, 1.6, -1.72], [2.95, 2.1, -1.68], DARK),
    ([1.75, 0.98, -4.2], [2.05, 1.3, -3.9], DARK),
];

/// Corners of the grow rack in the corner beside the door, right and front of the centre of the
/// habitat, and the heights of its boards.
const RACK: (Vec2, Vec2, [f32; 4]) = (
    Vec2::new(2.6, 2.7),
    Vec2::new(3.3, 4.1),
    [0.35, 0.95, 1.55, 1.86],
);

/// Where the round table stands, right and back of the centre of the habitat, its radius and height.
const TABLE: (Vec2, f32, f32) = (Vec2::new(-0.8, 2.2), 0.45, 0.72);

/// Adds the two mugs on the counter, the antenna of the radio and its lit dial.
fn galley(draft: &mut Draft) {
    furnish(draft, &GALLEY);
    draft.furnish(|soup| {
        soup.drum(Vec3::new(2.85, 0.92, -1.45), 0.04, 0.09, HATCH);
        soup.drum(Vec3::new(2.95, 0.92, -2.6), 0.04, 0.09, CRATE);
        soup.beam(
            Vec3::new(2.0, 1.3, -4.1),
            Vec3::new(2.0, 1.75, -4.1),
            0.01,
            DARK,
        );
    });
    draft.light(
        Glow::Screen,
        Vec3::new(1.8, 1.05, -3.9),
        Vec3::new(2.0, 1.22, -3.89),
    );
}

/// Adds the round table on its pedestal and the stool beside it.
fn table(draft: &mut Draft) {
    let (at, radius, height) = TABLE;
    let foot = Vec3::new(at.x, 0.0, at.y);
    draft.furnish(|soup| {
        soup.drum(foot, 0.08, height, DARK);
        soup.drum(foot + Vec3::Y * height, radius, 0.04, TRIM);
        soup.drum(foot - Vec3::Z * 0.75, 0.18, 0.45, PANEL);
    });
}

/// Adds a planter on the board whose top is `floor`, between the sides `lo` and `hi` of the rack, with
/// five leafy rows of heights that change with the `row` of the board.
fn planter(soup: &mut Soup, (lo, hi): (Vec2, Vec2), floor: f32, row: usize) {
    let soil = floor + 0.12;
    soup.slab(
        Vec3::new(lo.x + 0.1, floor, lo.y + 0.05),
        Vec3::new(hi.x - 0.1, soil, hi.y - 0.05),
        SOIL,
    );
    for k in 0..5 {
        let z = lo.y + 0.18 + 0.26 * k as f32;
        let tall = 0.18 + 0.06 * ((k + row) % 3) as f32;
        soup.slab(
            Vec3::new(lo.x + 0.21, soil, z),
            Vec3::new(hi.x - 0.21, soil + tall, z + 0.18),
            LEAF,
        );
    }
}

/// Adds the grow rack: its two sides, its boards, a planter on each of the three lower boards, and the
/// grow light under each board over a planter.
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
        for y in boards {
            let (from, to) = (
                Vec3::new(lo.x + 0.05, y, lo.y),
                Vec3::new(hi.x - 0.05, y + 0.04, hi.y),
            );
            soup.slab(from, to, TRIM);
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

/// Draws the galley, the radio, the table and the grow rack of the hall.
pub fn build(draft: &mut Draft) {
    galley(draft);
    table(draft);
    grow(draft);
}
