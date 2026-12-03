//! What a walking body stands on: walkable ground it has touched, ground too steep that it
//! slides down instead of falling, and the crease between two steep faces that holds it.

use bevy::prelude::*;

use super::controller::Motion;
use super::ground::{Ground, MIN_GROUND_NORMAL, RISING_SPEED, SKIN, snap_velocity, walkable};
use super::walk::Step;
use crate::space::footing;

/// Least normal height of ground a body slides down rather than falls past: a wall is not slid on.
const SLIDE_NORMAL: f32 = 0.1;

/// Metres over the skin within which ground too steep to stand on still carries a sliding body.
const SLIDE_GAP: f32 = 0.1;

/// Returns `floor` when it is ground too steep to stand on that carries a body which is not
/// rising: a body on it slides, it does not fall.
pub(super) fn steep(floor: Option<Ground>, rising: bool) -> Option<Ground> {
    floor.filter(|g| {
        let gap = g.gap <= SKIN + SLIDE_GAP;
        !rising && gap && (SLIDE_NORMAL..MIN_GROUND_NORMAL).contains(&g.normal.y)
    })
}

/// Returns the velocity of a body sliding down `ground` too steep to stand on, kept on it: it
/// gains speed downhill under friction, and with the pull that keeps it on the ground it is
/// never faster than [`footing::SLIDE_CAP`]. It cannot jump.
pub(super) fn slide_step(motion: &mut Motion, ground: Ground, step: &Step) -> Vec3 {
    motion.feet.coyote = 0.0;
    let along = footing::slide(motion.velocity, ground.normal, (step.gravity, step.dt));
    let kept = Vec3::Y * snap_velocity(ground.gap, step.dt);
    (along + kept).clamp_length_max(footing::SLIDE_CAP)
}

/// Returns the gap under which a body moving as `motion` lands on this step: one frame of the
/// fall it reaches on it, the gravity of the step included, see [`footing::landing`]. A body at
/// rest a hair over the ground lands on the first step, at any frame rate.
pub(super) fn touch(motion: &Motion, step: &Step) -> f32 {
    let fall = step.gravity * step.dt - motion.velocity.y;
    footing::landing(fall, step.dt, SKIN)
}

/// Returns the ground a walking body stands on: walkable `floor`, held a little steeper when it
/// stood on the last step, and, for a body that was not on the ground, only once it touches it,
/// within one frame of its fall, see [`touch`].
pub(super) fn stood(motion: &Motion, floor: Option<Ground>, step: &Step) -> Option<Ground> {
    walkable(floor, motion.velocity.y > RISING_SPEED, motion.grounded)
        .filter(|g| motion.grounded || g.gap <= touch(motion, step))
}

/// Returns `floor` as ground of the crease the body rests in, when it still rests on the two
/// steep faces that make it, and forgets the crease once it does not.
pub(super) fn creased(motion: &mut Motion, floor: Option<Ground>) -> Option<Ground> {
    let held = motion
        .feet
        .crease
        .zip(floor)
        .filter(|(_, g)| g.normal.y < MIN_GROUND_NORMAL && g.gap <= SKIN + SLIDE_GAP);
    motion.feet.crease = held.map(|(normal, _)| normal);
    held.map(|(normal, g)| Ground { normal, ..g }).or(floor)
}
