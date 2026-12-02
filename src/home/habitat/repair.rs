//! The repair bay, right of the hall: the repair station, a round pad on the floor under a gantry with
//! two arms, where every robot wakes and is mended, the rack of spare parts, and the crates of parts
//! under the window. The rest corner is in [`super::nook`].

use bevy::prelude::*;

use super::{Piece, furnish};
use crate::home::draft::Draft;
use crate::home::fixture::{Fitting, Fixture};
use crate::home::glow::Glow;
use crate::home::paint::{CRATE, DARK, HATCH, HAZARD, HULL, PANEL, TRIM};

/// Where the robot stands in the cradle, right and back of the centre of the habitat: the middle of
/// the round pad.
pub const CRADLE: Vec2 = Vec2::new(5.2, -1.8);

/// Radius in metres of the dark top of the pad and of the hazard ring around it, and the height of the
/// top above the floor. The pad lies on the floor: a body stands on it at the height of the floor.
pub const CIRCLE: (f32, f32, f32) = (0.78, 0.9, 0.02);

/// Where the passage to the hall opens, right and back of the centre of the habitat: what a robot
/// that wakes in the repair bay looks at.
const PASSAGE: Vec2 = Vec2::new(3.4, 0.0);

/// Where robots wake, on the floor right and back of the centre of the habitat, each with the point of
/// the floor it looks at: the middle of the pad, three places around it on the side of the room, the
/// gantry being on the other, and the hall inside the door, looking into the hall. They lie 1.15 m or
/// more apart, so two robots on two of them never touch.
pub const BERTHS: [(Vec2, Vec2); 5] = [
    (CRADLE, PASSAGE),
    (Vec2::new(4.05, -1.8), PASSAGE),
    (Vec2::new(5.2, -0.65), PASSAGE),
    (Vec2::new(5.2, -2.95), PASSAGE),
    (Vec2::new(1.5, 3.0), Vec2::new(0.5, -1.0)),
];

/// The repair station: the two posts of the gantry, their header, the beam over the cradle, the head
/// of the tool and the panel on the wall.
const STATION: [Piece; 6] = [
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

/// The crates of spare parts under the east window, clear of the gantry and of the way to the rest
/// corner, and the lid of the open one.
const CRATES: [Piece; 4] = [
    ([6.15, 0.0, 0.0], [6.7, 0.5, 0.6], CRATE),
    ([6.2, 0.5, 0.1], [6.6, 0.78, 0.5], HATCH),
    ([6.15, 0.0, 0.7], [6.7, 0.45, 1.3], TRIM),
    ([6.2, 0.45, 0.75], [6.65, 0.48, 1.25], DARK),
];

/// Adds the round pad of the cradle: the hazard ring on the floor, the dark top inside it and the
/// plate at its middle, with the cable that feeds it from the panel of the gantry.
fn pad(draft: &mut Draft) {
    let foot = Vec3::new(CRADLE.x, 0.0, CRADLE.y);
    draft.furnish(|soup| {
        soup.drum(foot, CIRCLE.1, CIRCLE.2 * 0.5, HAZARD);
        soup.drum(foot, CIRCLE.0, CIRCLE.2, DARK);
        soup.drum(foot + Vec3::Y * CIRCLE.2, 0.3, 0.004, PANEL);
        let (wall, floor) = (Vec3::new(6.62, 0.9, -1.8), Vec3::new(6.62, 0.02, -1.8));
        soup.beam(wall, floor, 0.02, DARK);
        soup.beam(
            floor,
            Vec3::new(CRADLE.x + CIRCLE.1, 0.02, -1.8),
            0.02,
            DARK,
        );
    });
}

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

/// Adds the lights of the repair station, which brighten while it works: the head of the tool, the
/// strips of the panel and the eight lamps set in the top of the pad, with the lamp they cast their
/// light from.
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
    for k in 0..8 {
        let at = CRADLE + Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * 0.62;
        let lo = Vec3::new(at.x - 0.05, CIRCLE.2, at.y - 0.05);
        draft.light(Glow::Repair, lo, lo + Vec3::new(0.1, 0.004, 0.1));
    }
    draft.lamp(Glow::Repair, Vec3::new(CRADLE.x, 2.2, CRADLE.y));
}

/// Returns the repair station as the robot uses it: outlined by its gantry, its tool head and its
/// panel, and aimed at by the posts and the panel on the wall, beside the cradle the robot stands in.
pub fn fitting() -> Fitting {
    let posts = [STATION[5], STATION[6], STATION[7], STATION[10]];
    Fitting::of(Fixture::Cradle, &STATION[5..], &posts)
}

/// Draws the furniture of the repair bay.
pub fn build(draft: &mut Draft) {
    pad(draft);
    furnish(draft, &STATION);
    furnish(draft, &RACK);
    furnish(draft, &CRATES);
    arms(draft);
    lights(draft);
}
