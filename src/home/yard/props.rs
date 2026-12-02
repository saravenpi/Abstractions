//! The lamps on posts along the path, lit at night, and the crates of supplies stacked on pallets
//! by the habitat, the station and the tanks.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::plinth;
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{CRATE, DARK, DECK, HATCH, TRIM};
use crate::home::soup::Rgb;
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

/// Where each crate stands, east and south of the base centre, the length of its sides in metres, its
/// colour and its turn in radians.
const CRATES: [(Vec2, f32, Rgb, f32); 5] = [
    (Vec2::new(-4.0, 9.4), 0.9, CRATE, 0.0),
    (Vec2::new(-4.0, 10.6), 0.7, HATCH, 0.2),
    (Vec2::new(4.6, -5.4), 0.8, CRATE, 0.4),
    (Vec2::new(1.4, -18.2), 0.7, TRIM, -0.3),
    (Vec2::new(5.6, -2.6), 0.9, CRATE, 0.9),
];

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

/// Adds one crate of side `size` on its pallet at `spot`, with a lid of trim.
fn crate_on(draft: &mut Draft, spot: Spot, size: f32, rgb: Rgb) {
    let half = size * 0.5;
    plinth(draft, spot, Vec2::splat(half + 0.08), DARK);
    draft.deck(
        Vec3::new(-half, 0.0, -half),
        Vec3::new(half, size, half),
        rgb,
    );
    draft.draw(|soup| {
        soup.slab(
            Vec3::new(-half - 0.02, size - 0.1, -half - 0.02),
            Vec3::new(half + 0.02, size + 0.02, half + 0.02),
            TRIM,
        );
    });
}

/// Draws the lamp posts and the crates.
pub fn build(draft: &mut Draft) {
    for spot in POSTS {
        post(draft, spot);
    }
    for (at, size, rgb, yaw) in CRATES {
        crate_on(draft, Spot { at, yaw }, size, rgb);
    }
}
