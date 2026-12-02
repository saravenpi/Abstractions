//! The repair bay, right of the hall: the repair station, a cradle on the floor under a gantry with
//! two arms, the rack of spare parts, and the corner where the robot rests and charges.

use bevy::prelude::*;

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::fixture::{Fitting, Fixture};
use crate::home::glow::Glow;
use crate::home::paint::{DARK, HATCH, HAZARD, HULL, PANEL, SEAT, TRIM};

/// Where the robot stands in the cradle, right and back of the centre of the habitat.
pub const CRADLE: Vec2 = Vec2::new(5.2, -1.8);

/// The repair station: the plate of the cradle with its four hazard corners, the two posts of the
/// gantry, their header, the beam over the cradle, the head of the tool and the panel on the wall.
const STATION: [Piece; 11] = [
    ([4.4, 0.0, -2.6], [6.0, 0.02, -1.0], DARK),
    ([4.4, 0.02, -2.6], [4.7, 0.025, -2.3], HAZARD),
    ([5.7, 0.02, -2.6], [6.0, 0.025, -2.3], HAZARD),
    ([4.4, 0.02, -1.3], [4.7, 0.025, -1.0], HAZARD),
    ([5.7, 0.02, -1.3], [6.0, 0.025, -1.0], HAZARD),
    ([6.35, 0.0, -2.7], [6.6, 2.6, -2.45], TRIM),
    ([6.35, 0.0, -1.15], [6.6, 2.6, -0.9], TRIM),
    ([6.35, 2.4, -2.7], [6.6, 2.6, -0.9], TRIM),
    ([4.9, 2.4, -2.0], [6.6, 2.6, -1.6], TRIM),
    ([5.1, 1.88, -1.9], [5.3, 2.0, -1.7], DARK),
    ([6.6, 0.9, -2.4], [6.75, 2.0, -1.2], PANEL),
];

/// The rack of spare parts against the back wall: its sides, its boards and the parts on them.
const RACK: [Piece; 9] = [
    ([3.7, 0.0, -4.25], [3.76, 1.9, -3.8], TRIM),
    ([5.44, 0.0, -4.25], [5.5, 1.9, -3.8], TRIM),
    ([3.76, 0.5, -4.25], [5.44, 0.56, -3.8], TRIM),
    ([3.76, 1.1, -4.25], [5.44, 1.16, -3.8], TRIM),
    ([3.76, 1.7, -4.25], [5.44, 1.76, -3.8], TRIM),
    ([3.9, 0.56, -4.2], [4.5, 0.76, -3.9], HATCH),
    ([4.7, 0.56, -4.2], [5.3, 0.9, -3.9], DARK),
    ([3.9, 1.16, -4.2], [4.2, 1.5, -3.9], HULL),
    ([4.5, 1.16, -4.15], [5.3, 1.28, -3.95], HATCH),
];

/// The corner where the robot rests: the couch, its cushion and pillow, the charging panel on the
/// wall and a side table.
const REST: [Piece; 5] = [
    ([5.75, 0.0, 2.2], [6.75, 0.42, 4.2], DARK),
    ([5.8, 0.42, 2.25], [6.7, 0.54, 4.15], SEAT),
    ([5.9, 0.54, 3.7], [6.6, 0.64, 4.1], HATCH),
    ([5.8, 0.75, 4.17], [6.7, 1.7, 4.25], PANEL),
    ([5.2, 0.0, 3.6], [5.65, 0.5, 4.15], TRIM),
];

/// Adds the two arms that hang from the beam of the gantry over the cradle.
fn arms(draft: &mut Draft) {
    let root = Vec3::new(CRADLE.x, 2.4, CRADLE.y);
    let elbow = Vec3::new(5.6, 2.05, -1.45);
    let claw = Vec3::new(4.75, 2.0, -2.2);
    draft.furnish(|soup| {
        soup.beam(root, elbow, 0.05, DARK);
        soup.beam(elbow, Vec3::new(5.25, 1.98, -1.75), 0.04, DARK);
        soup.beam(root, claw, 0.04, DARK);
        soup.beam(claw, claw - Vec3::Y * 0.12, 0.025, HATCH);
    });
}

/// Adds the lights of the repair station, which brighten while it works, with the lamp they cast
/// their light from, and the strip of the charging panel.
fn lights(draft: &mut Draft) {
    draft.light(
        Glow::Repair,
        Vec3::new(5.14, 1.84, -1.86),
        Vec3::new(5.26, 1.88, -1.74),
    );
    for k in 0..3 {
        let y = 1.2 + 0.25 * k as f32;
        draft.light(
            Glow::Repair,
            Vec3::new(6.57, y, -2.2),
            Vec3::new(6.6, y + 0.1, -1.4),
        );
    }
    draft.lamp(Glow::Repair, Vec3::new(CRADLE.x, 2.2, CRADLE.y));
    draft.light(
        Glow::Dock,
        Vec3::new(5.9, 1.78, 4.2),
        Vec3::new(6.6, 1.82, 4.25),
    );
}

/// Returns the repair station as the robot uses it: outlined by its gantry, its tool head and its
/// panel, and aimed at by the posts and the panel on the wall, beside the cradle the robot stands in.
pub fn fitting() -> Fitting {
    let posts = [STATION[5], STATION[6], STATION[7], STATION[10]];
    Fitting::of(Fixture::Cradle, &STATION[5..], &posts)
}

/// Draws the furniture of the repair bay.
pub fn build(draft: &mut Draft) {
    furnish(draft, &STATION);
    furnish(draft, &RACK);
    furnish(draft, &REST);
    arms(draft);
    lights(draft);
}
