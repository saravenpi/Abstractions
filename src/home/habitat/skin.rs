//! What makes the shell of the habitat read as a built module and not a box: the ribs of its steel frame
//! standing out of the cladding, a steel band over the edge of the floor and a drip edge round the roof,
//! the frame of the door and the housing of its motor, the jacks it stands on with their foot pads, and
//! the conduits that carry the cables of the yard up its walls to the roof. Halley VI is the model: steel
//! frames clad in insulated composite panels, raised on hydraulic legs
//! (https://www.hbarchitects.co.uk/halley-vi-british-antarctic-research-station/).

use bevy::prelude::*;

use super::porch::RAIL;
use super::shell::EAVES;
use super::{DOOR, DOORWAY, SIZE, SOCKETS, THICK};
use crate::home::draft::Draft;
use crate::home::paint::{DARK, TRIM};

/// Where the ribs stand along each wall: across the front and the back wall, and along the two end walls,
/// clear of the windows, the door and the cabinets.
const RIBS: [&[f32]; 4] = [
    &[-6.1, -2.8, -1.1, 5.85],
    &[-6.1, -2.4, -1.0, 3.6, 5.85],
    &[-2.7, 3.3],
    &[-2.7, 3.3],
];

/// Width of a rib and how far it stands out of the wall, in metres.
const RIB: (f32, f32) = (0.14, 0.07);

/// How far the band over the edge of the floor and the drip edge of the roof stand out, in metres.
const BAND: f32 = 0.04;

/// Where the jacks stand along the long walls and along the end walls, and their half width, in metres.
const JACKS: ([f32; 5], [f32; 2], f32) = ([-6.6, -3.3, 0.0, 3.3, 6.6], [-2.0, 2.0], 0.08);

/// Distance in metres between two clamps of a conduit.
const CLAMP: f32 = 0.6;

/// Half the side and the thickness of the foot pad of a jack, in metres.
const PAD: (f32, f32) = (0.22, 0.14);

/// Returns the low and high corner of a slab out of the outer face of wall `wall` (front, back, west,
/// east) from `from` to `to` along it, `rise` high, from `off` to `off + proud` metres out of the face.
fn out_of(
    wall: usize,
    (from, to): (f32, f32),
    rise: (f32, f32),
    (off, proud): (f32, f32),
) -> (Vec3, Vec3) {
    let (x, z) = (SIZE.x * 0.5 + off, SIZE.z * 0.5 + off);
    let (a, b) = match wall {
        0 => (Vec3::new(from, rise.0, z), Vec3::new(to, rise.1, z + proud)),
        1 => (
            Vec3::new(from, rise.0, -z - proud),
            Vec3::new(to, rise.1, -z),
        ),
        2 => (
            Vec3::new(-x - proud, rise.0, from),
            Vec3::new(-x, rise.1, to),
        ),
        _ => (Vec3::new(x, rise.0, from), Vec3::new(x + proud, rise.1, to)),
    };
    (a.min(b), a.max(b))
}

/// Adds the ribs of the frame on the four outer walls, from under the floor to the eaves, the band over the
/// edge of the floor and the drip edge round the roof.
fn frame(draft: &mut Draft) {
    let length = |wall: usize| [SIZE.x, SIZE.z][wall / 2] * 0.5 + BAND;
    draft.draw(|soup| {
        for (wall, ribs) in RIBS.iter().enumerate() {
            for at in ribs.iter() {
                let span = (at - RIB.0 * 0.5, at + RIB.0 * 0.5);
                let (lo, hi) = out_of(wall, span, (-THICK.2, SIZE.y), (0.0, RIB.1));
                soup.slab(lo, hi, TRIM);
            }
            let reach = (-length(wall), length(wall));
            let (lo, hi) = out_of(wall, reach, (-THICK.2 - 0.03, -0.02), (0.0, BAND));
            soup.slab(lo, hi, DARK);
            let eaves = (-length(wall) - EAVES, length(wall) + EAVES);
            let drip = (SIZE.y - 0.04, SIZE.y + THICK.3 + 0.03);
            let (lo, hi) = out_of(wall, eaves, drip, (EAVES, BAND));
            soup.slab(lo, hi, TRIM);
        }
    });
}

/// Adds the frame of the door: a jamb left of the doorway, a stop where the open leaf comes to rest, and
/// the housing of the motor over the rail.
fn surround(draft: &mut Draft) {
    let (front, x, half) = (SIZE.z * 0.5, DOOR.x, DOORWAY.x * 0.5);
    draft.draw(|soup| {
        soup.slab(
            Vec3::new(x - half - 0.35, 0.0, front),
            Vec3::new(x - half - 0.06, RAIL + 0.06, front + 0.14),
            DARK,
        );
        soup.slab(
            Vec3::new(x + 2.02, 0.0, front),
            Vec3::new(x + 2.17, RAIL + 0.06, front + 0.14),
            DARK,
        );
        soup.slab(
            Vec3::new(x - half - 0.35, RAIL + 0.06, front),
            Vec3::new(x + 2.17, 2.48, front + 0.16),
            TRIM,
        );
    });
}

/// Adds the jacks under the edge of the floor, each on a foot pad on the ground.
fn jacks(draft: &mut Draft) {
    let (x, z, half) = (SIZE.x * 0.5, SIZE.z * 0.5, JACKS.2);
    let long = JACKS
        .0
        .iter()
        .flat_map(|at| [Vec2::new(*at, z - half), Vec2::new(*at, half - z)]);
    let ends = JACKS
        .1
        .iter()
        .flat_map(|at| [Vec2::new(x - half, *at), Vec2::new(half - x, *at)]);
    let spots: Vec<Vec2> = long.chain(ends).collect();
    for at in spots {
        draft.leg(at, -THICK.2, half, DARK);
        let ground = draft.ground(at);
        let side = Vec3::new(PAD.0, 0.0, PAD.0);
        let foot = Vec3::new(at.x, ground, at.y);
        draft.draw(|soup| {
            soup.slab(
                foot - side - Vec3::Y * PAD.1 * 0.5,
                foot + side + Vec3::Y * PAD.1 * 0.5,
                TRIM,
            )
        });
    }
}

/// Adds the conduits up the back wall from the battery cabinet and up the west wall from the junction of
/// the mast, each to the eaves, with a clamp every [`CLAMP`].
fn conduits(draft: &mut Draft) {
    let (x, z) = (SIZE.x * 0.5, SIZE.z * 0.5);
    let runs = [
        (Vec3::new(SOCKETS[0].x, 1.6, -z - 0.06), Vec3::NEG_Z),
        (Vec3::new(-x - 0.06, 0.9, SOCKETS[1].z), Vec3::NEG_X),
    ];
    draft.draw(|soup| {
        for (foot, out) in runs {
            let top = Vec3::new(foot.x, SIZE.y - 0.06, foot.z);
            soup.beam(foot, top, 0.035, DARK);
            for k in 0..((top.y - foot.y) / CLAMP) as usize {
                let at = foot + Vec3::Y * (k as f32 + 0.5) * CLAMP - out * 0.02;
                soup.slab(
                    at - Vec3::splat(0.06),
                    at + Vec3::new(0.06, 0.03, 0.06),
                    TRIM,
                );
            }
        }
    });
}

/// Draws the frame, the door surround, the jacks and the conduits of the habitat.
pub fn build(draft: &mut Draft) {
    frame(draft);
    surround(draft);
    jacks(draft);
    conduits(draft);
}
