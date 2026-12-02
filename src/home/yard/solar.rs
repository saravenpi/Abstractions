//! The solar panels north of the habitat: three tilted panels on posts, each on its plinth, and the
//! cables from their junction box to the battery cabinet on the back wall of the habitat.

use bevy::prelude::*;

use super::plinth;
use crate::home::block::Block;
use crate::home::cables;
use crate::home::draft::Draft;
use crate::home::habitat::{self, SOCKETS};
use crate::home::paint::{DECK, SOLAR, TRIM};
use crate::home::tune::Spot;

/// Where the panels stand, east and south of the base centre.
const SPOTS: [Vec2; 3] = [
    Vec2::new(-18.0, -2.0),
    Vec2::new(-13.5, -2.0),
    Vec2::new(-9.0, -2.0),
];

/// Length, thickness and depth of a panel in metres.
const PANEL: Vec3 = Vec3::new(3.5, 0.06, 2.1);

/// Height in metres of the middle of a panel above its plinth, and its tilt toward the south in radians.
const RAISE: (f32, f32) = (1.52, 0.5);

/// Where the cable to the habitat leaves the junction box of the middle panel.
const PLUG: Vec3 = Vec3::new(1.5, 0.4, 0.7);

/// Adds one panel on its two posts at `at`: a frame of trim and the dark cells on it.
fn panel(draft: &mut Draft, at: Vec2) {
    plinth(draft, Spot { at, yaw: 0.0 }, Vec2::new(1.9, 0.9), DECK);
    let rot = Quat::from_rotation_x(RAISE.1);
    let middle = Vec3::Y * RAISE.0;
    let frame = Block {
        at: middle,
        rot,
        size: PANEL,
    };
    let cells = Block {
        at: middle + rot * Vec3::Y * 0.05,
        rot,
        size: PANEL - Vec3::new(0.2, 0.0, 0.2),
    };
    draft.draw(|soup| {
        for x in [-1.2, 1.2] {
            soup.beam(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(x, RAISE.0, 0.0),
                0.06,
                TRIM,
            );
        }
        soup.block(frame, TRIM);
        soup.block(cells, SOLAR);
    });
}

/// Draws the three panels, the junction box of the middle one and the cables from it to the habitat.
pub fn build(draft: &mut Draft) {
    panel(draft, SPOTS[0]);
    panel(draft, SPOTS[2]);
    panel(draft, SPOTS[1]);
    draft.draw(|soup| {
        soup.slab(Vec3::new(1.3, 0.0, 0.3), Vec3::new(1.7, 0.5, 0.7), TRIM);
    });
    let plug = draft.at(PLUG);
    let socket = habitat::pose(draft.lot).transform_point3(SOCKETS[0]);
    cables::build(draft, plug, socket);
}
