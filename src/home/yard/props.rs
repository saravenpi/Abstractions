//! The lamps on posts along the path, lit at night.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::plinth;
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{DARK, DECK, TRIM};
use crate::home::tune::Spot;

/// Where each lamp post stands, with its arm turned over the path.
const POSTS: [Spot; 4] = [
    Spot {
        at: Vec2::new(-8.3, 19.2),
        yaw: PI,
    },
    Spot {
        at: Vec2::new(-1.3, 21.6),
        yaw: 2.6,
    },
    Spot {
        at: Vec2::new(-3.7, -12.8),
        yaw: 0.0,
    },
    Spot {
        at: Vec2::new(1.6, -21.0),
        yaw: 0.0,
    },
];

/// Height in metres of a lamp post, and the reach of its arm.
const POST: (f32, f32) = (3.2, 0.5);

/// Adds one lamp post at `spot`: the post, its arm, the head and the light under it.
fn post(draft: &mut Draft, spot: Spot) {
    plinth(draft, spot, Vec2::splat(0.25), DECK);
    let (top, reach) = POST;
    draft.draw(|soup| {
        soup.beam(Vec3::ZERO, Vec3::Y * top, 0.05, DARK);
        soup.beam(Vec3::Y * top, Vec3::new(reach, top, 0.0), 0.04, DARK);
        soup.slab(
            Vec3::new(reach - 0.2, top - 0.1, -0.12),
            Vec3::new(reach + 0.2, top, 0.12),
            TRIM,
        );
    });
    draft.light(
        Glow::Post,
        Vec3::new(reach - 0.16, top - 0.14, -0.09),
        Vec3::new(reach + 0.16, top - 0.1, 0.09),
    );
    draft.lamp(Glow::Post, Vec3::new(reach, top - 0.3, 0.0));
}

/// Draws the lamp posts.
pub fn build(draft: &mut Draft) {
    for spot in POSTS {
        post(draft, spot);
    }
}
