//! The shell of the habitat: the foundation down to the ground, the floor, the four outer walls with
//! their windows and the doorway, the two walls between the rooms, and the roof.

use bevy::prelude::*;

use super::wall::{Gap, Run};
use super::{DOOR, DOORWAY, FEET, ROOMS, SIZE, THICK};
use crate::home::draft::Draft;
use crate::home::paint::{BEVEL, DARK, FLOOR, HULL, TRIM};
use crate::home::tune::SINK;

/// Distance in metres the roof reaches past the walls.
pub const EAVES: f32 = 0.2;

/// Distance in metres the foundation stands back under the edge of the floor.
const SET_BACK: f32 = 0.12;

/// Sill and head of a window above the floor, in metres.
const WINDOW: (f32, f32) = (1.0, 2.0);

/// Width and height in metres of the opening between two rooms.
const PASSAGE: Vec2 = Vec2::new(1.6, 2.3);

/// Returns a window from `from` to `to` along its wall.
const fn window(from: f32, to: f32, rise: (f32, f32)) -> Gap {
    Gap {
        span: (from, to),
        rise,
        glass: true,
    }
}

/// Adds the floor and the roof, each one level slab.
fn slabs(draft: &mut Draft) {
    let half = Vec3::new(SIZE.x * 0.5, 0.0, SIZE.z * 0.5);
    draft.deck(-half - Vec3::Y * THICK.2, half, FLOOR);
    let eaves = Vec3::new(EAVES, 0.0, EAVES);
    let (lo, hi) = (-half - eaves, half + eaves);
    draft.deck(
        lo + Vec3::Y * SIZE.y,
        hi + Vec3::Y * (SIZE.y + THICK.3),
        HULL,
    );
}

/// Adds the foundation: four walls from under the floor down into the lowest ground under the habitat, set
/// back by [`SET_BACK`] under the edge of the floor so the module reads as raised on its jacks.
fn foundation(draft: &mut Draft) {
    let (x, z, t) = (SIZE.x * 0.5 - SET_BACK, SIZE.z * 0.5 - SET_BACK, THICK.0);
    let (low, top) = (draft.lowest(&FEET) - SINK, -THICK.2);
    let sides = [
        (Vec3::new(-x, low, z - t), Vec3::new(x, top, z)),
        (Vec3::new(-x, low, -z), Vec3::new(x, top, t - z)),
        (Vec3::new(-x, low, t - z), Vec3::new(t - x, top, z - t)),
        (Vec3::new(x - t, low, t - z), Vec3::new(x, top, z - t)),
    ];
    draft.draw(|soup| {
        for (lo, hi) in sides {
            soup.slab(lo, hi, DARK);
        }
    });
}

/// Adds the front wall with the doorway between two windows, and the back wall with the window of the
/// hall that looks to the landing pad.
fn long_walls(draft: &mut Draft) {
    let (x, z, t) = (SIZE.x * 0.5, SIZE.z * 0.5, THICK.0);
    let door = DOOR.x + x;
    let doorway = Gap {
        span: (door - DOORWAY.x * 0.5, door + DOORWAY.x * 0.5),
        rise: (0.0, DOORWAY.y),
        glass: false,
    };
    let front = Run {
        start: Vec3::new(-x, 0.0, z - t),
        along: Vec3::X,
        length: SIZE.x,
        thick: t,
    };
    let gaps = [
        window(1.4, 3.4, WINDOW),
        doorway,
        window(10.9, 12.3, WINDOW),
    ];
    front.build(draft, &gaps, HULL);
    let back = Run {
        start: Vec3::new(-x, 0.0, -z),
        ..front
    };
    back.build(draft, &[window(6.6, 9.6, (1.1, 2.1))], HULL);
}

/// Adds the two end walls, each with a window, and the two walls between the rooms, each with a passage.
fn cross_walls(draft: &mut Draft) {
    let (x, z, t) = (SIZE.x * 0.5, SIZE.z * 0.5, THICK.0);
    let west = Run {
        start: Vec3::new(-x, 0.0, t - z),
        along: Vec3::Z,
        length: SIZE.z - 2.0 * t,
        thick: t,
    };
    west.build(draft, &[window(3.25, 5.25, (1.3, 2.1))], HULL);
    let east = Run {
        start: Vec3::new(x - t, 0.0, t - z),
        ..west
    };
    east.build(draft, &[window(3.85, 5.65, WINDOW)], HULL);
    let middle = west.length * 0.5;
    let passage = Gap {
        span: (middle - PASSAGE.x * 0.5, middle + PASSAGE.x * 0.5),
        rise: (0.0, PASSAGE.y),
        glass: false,
    };
    for at in [ROOMS.0, ROOMS.1] {
        let inner = Run {
            start: Vec3::new(at - THICK.1 * 0.5, 0.0, t - z),
            thick: THICK.1,
            ..west
        };
        inner.build(draft, &[passage], BEVEL);
    }
}

/// Adds a square post of trim at each corner of the habitat, from the foundation to the roof.
fn corners(draft: &mut Draft) {
    let (x, z) = (SIZE.x * 0.5, SIZE.z * 0.5);
    draft.draw(|soup| {
        for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let out = Vec3::new(sx * (x + 0.04), -THICK.2, sz * (z + 0.04));
            let inner = Vec3::new(sx * (x - 0.3), SIZE.y, sz * (z - 0.3));
            soup.slab(out.min(inner), out.max(inner), TRIM);
        }
    });
}

/// Draws the shell of the habitat.
pub fn build(draft: &mut Draft) {
    slabs(draft);
    foundation(draft);
    long_walls(draft);
    cross_walls(draft);
    corners(draft);
}
