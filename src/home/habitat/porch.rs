//! The porch: a landing at the height of the floor in front of the doorway, a ramp from it down to
//! the ground, an awning over the door and its rail, and the switch of the door on both sides of the wall.

use bevy::prelude::*;

use super::{DOOR, DOORWAY, SIZE, THICK};
use crate::home::block::Block;
use crate::home::draft::Draft;
use crate::home::glow::Glow;
use crate::home::paint::{DARK, DECK, HAZARD, TRIM};

/// How far the landing reaches in front of the wall, and half its width, in metres.
const LANDING: (f32, f32) = (1.6, 1.2);

/// Half the width and half the thickness of the ramp in metres, and the steepest slope it takes
/// while a longer one fits, as rise over run: about 20 degrees.
const RAMP: (f32, f32, f32) = (1.0, 0.06, 0.36);

/// Lengths in metres the ramp is tried at, shortest first. The last is taken when none is gentle
/// enough, on the roughest ground a site may have: it is still walkable.
const RUNS: [f32; 8] = [2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0, 5.5];

/// Height in metres of the rail the door leaf hangs from, above the floor.
pub const RAIL: f32 = 2.28;

/// Adds the landing in front of the doorway, on two legs.
fn landing(draft: &mut Draft) {
    let (front, edge) = (SIZE.z * 0.5, SIZE.z * 0.5 + LANDING.0);
    let (lo, hi) = (DOOR.x - LANDING.1, DOOR.x + LANDING.1);
    draft.deck(
        Vec3::new(lo, -2.0 * RAMP.1, front),
        Vec3::new(hi, 0.0, edge),
        DECK,
    );
    for x in [lo + 0.1, hi - 0.1] {
        draft.leg(Vec2::new(x, edge - 0.1), -2.0 * RAMP.1, 0.06, DARK);
    }
}

/// Adds the ramp from the edge of the landing down to the ground: the shortest of [`RUNS`] that is
/// no steeper than the slope of [`RAMP`].
fn ramp(draft: &mut Draft) {
    let edge = SIZE.z * 0.5 + LANDING.0;
    let drop = |run: f32| -draft.ground(Vec2::new(DOOR.x, edge + run));
    let gentle = RUNS.into_iter().find(|run| drop(*run) <= run * RAMP.2);
    let run = gentle.unwrap_or(RUNS[RUNS.len() - 1]);
    let top = Vec3::new(DOOR.x, -RAMP.1, edge);
    let foot = Vec3::new(DOOR.x, -drop(run) - RAMP.1 - 0.03, edge + run);
    let side = Vec3::X * RAMP.0;
    let other = (foot - top).normalize().cross(side).normalize() * RAMP.1;
    draft.draw(|soup| soup.block(Block::along(top, foot, side, other), DECK));
}

/// Adds the rail the door leaf slides on and the awning over the doorway and the open leaf.
fn awning(draft: &mut Draft) {
    let (front, x) = (SIZE.z * 0.5, DOOR.x);
    draft.draw(|soup| {
        soup.slab(
            Vec3::new(x - 0.75, RAIL, front),
            Vec3::new(x + 2.1, RAIL + 0.06, front + 0.12),
            DARK,
        );
        soup.slab(
            Vec3::new(x - 1.1, 2.5, front),
            Vec3::new(x + 2.2, 2.58, front + 1.2),
            TRIM,
        );
        for at in [x - 1.0, x + 2.1] {
            let (wall, tip) = (Vec3::new(at, 2.1, front), Vec3::new(at, 2.5, front + 1.1));
            soup.beam(wall, tip, 0.025, DARK);
        }
    });
}

/// Adds the status strip on the housing of the door motor with the lamp under it that lights the porch,
/// the lit switch of the door outside on its jamb and inside, and the hazard marks on the floor at the threshold.
fn fittings(draft: &mut Draft) {
    let (front, inner, x) = (SIZE.z * 0.5, SIZE.z * 0.5 - THICK.0, DOOR.x);
    draft.light(
        Glow::Strip,
        Vec3::new(x - 0.4, RAIL + 0.1, front + 0.16),
        Vec3::new(x + 0.4, RAIL + 0.15, front + 0.19),
    );
    draft.lamp(Glow::Strip, Vec3::new(x, RAIL - 0.2, front + 0.7));
    let side = x - DOORWAY.x * 0.5 - 0.3;
    for (near, far) in [(front + 0.14, front + 0.17), (inner - 0.03, inner)] {
        draft.light(
            Glow::Strip,
            Vec3::new(side - 0.06, 1.15, near),
            Vec3::new(side + 0.06, 1.35, far),
        );
    }
    draft.draw(|soup| {
        for at in [x - DOORWAY.x * 0.5 - 0.1, x + DOORWAY.x * 0.5] {
            let (lo, hi) = (
                Vec3::new(at, 0.0, front),
                Vec3::new(at + 0.1, 0.01, front + 0.6),
            );
            soup.slab(lo, hi, HAZARD);
        }
    });
}

/// Draws the porch.
pub fn build(draft: &mut Draft) {
    landing(draft);
    ramp(draft);
    awning(draft);
    fittings(draft);
}
