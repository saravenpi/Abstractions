//! What runs through the three rooms: two pipes along the back wall under the ceiling on their brackets,
//! the cable tray along the front wall, the conduit that drops to the console, and the guide lines on the
//! floor from the door to the workbench and to the pad of the repair station.

use bevy::prelude::*;

use super::repair::{CIRCLE, CRADLE};
use super::{DOOR, ROOMS, SIZE, THICK};
use crate::home::draft::Draft;
use crate::home::paint::{BEVEL, DARK, EDGE, TRIM};

/// Height in metres of the two pipes above the floor, and their half widths.
const PIPES: [(f32, f32); 2] = [(2.5, 0.045), (2.63, 0.03)];

/// Half the width in metres of a guide line on the floor, and its height.
const LINE: (f32, f32) = (0.03, 0.004);

/// Returns the guide lines on the floor, each from one point to another along the floor, right and
/// back of the centre of the habitat: from inside the door to the middle of the hall, across the hall
/// from the passage of the workshop bay to that of the repair bay, on to the work zone of the bench,
/// and to the edge of the pad.
fn lines() -> [(Vec2, Vec2); 5] {
    let hall = Vec2::new(DOOR.x, 0.0);
    [
        (Vec2::new(DOOR.x, SIZE.z * 0.5 - THICK.0), hall),
        (Vec2::new(ROOMS.0, 0.0), Vec2::new(ROOMS.1, 0.0)),
        (Vec2::new(-4.9, 0.0), Vec2::new(ROOMS.0, 0.0)),
        (Vec2::new(ROOMS.1, 0.0), Vec2::new(CRADLE.x, 0.0)),
        (Vec2::new(CRADLE.x, 0.0), CRADLE + Vec2::Y * CIRCLE.1),
    ]
}

/// Adds the guide lines on the floor.
fn guides(draft: &mut Draft) {
    draft.furnish(|soup| {
        for (from, to) in lines() {
            let (lo, hi) = (
                from.min(to) - Vec2::splat(LINE.0),
                from.max(to) + Vec2::splat(LINE.0),
            );
            soup.slab(
                Vec3::new(lo.x, 0.0, lo.y),
                Vec3::new(hi.x, LINE.1, hi.y),
                EDGE,
            );
        }
    });
}

/// Adds the two pipes along the back wall with a bracket every 2.6 m, the cable tray along the front
/// wall, and the conduit down the back wall to the console.
fn runs(draft: &mut Draft) {
    let (x, back, front) = (
        SIZE.x * 0.5 - THICK.0,
        THICK.0 - SIZE.z * 0.5,
        SIZE.z * 0.5 - THICK.0,
    );
    draft.furnish(|soup| {
        for (k, (y, half)) in PIPES.into_iter().enumerate() {
            let z = back + 0.1 + 0.06 * k as f32;
            soup.beam(Vec3::new(-x, y, z), Vec3::new(x, y, z), half, BEVEL);
        }
        for k in 0..5 {
            let at = -5.2 + 2.6 * k as f32;
            soup.slab(
                Vec3::new(at, 2.42, back),
                Vec3::new(at + 0.06, 2.7, back + 0.2),
                DARK,
            );
        }
        soup.slab(
            Vec3::new(-x, 2.55, front - 0.12),
            Vec3::new(x, 2.58, front),
            TRIM,
        );
        soup.beam(
            Vec3::new(2.2, 2.5, back + 0.06),
            Vec3::new(2.2, 1.0, back + 0.06),
            0.025,
            DARK,
        );
    });
}

/// Draws the pipes, the cables and the guide lines of the habitat.
pub fn build(draft: &mut Draft) {
    runs(draft);
    guides(draft);
}
