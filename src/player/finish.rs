//! Where a body ends its step: the ground plane its move starts with, the step it climbs, and
//! how far under it the snap looks for the ground and pulls it down.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::climb::Reach;
use super::controller::Motion;
use super::env::{Env, Moved};
use super::ground::{SKIN, snap};
use super::ride::Rider;
use crate::space::footing;

/// Returns how far under a body moving as `motion` the snap looks for the ground: nowhere off its
/// feet (`on_foot` false, swimming or in the air), `reach` metres when it stood on the ground on
/// the last step (`was`), and only one frame of its fall over `dt` seconds when it lands, so a
/// landing is never pulled down from higher than the fall itself would have taken it.
pub(super) fn snapping(
    motion: &Motion,
    (was, on_foot): (bool, bool),
    (reach, dt): (f32, f32),
) -> Option<f32> {
    let footed = motion.grounded && !motion.swimming && on_foot;
    let landing = footing::landing(-motion.velocity.y, dt, SKIN);
    footed.then_some(if was { reach } else { landing })
}

/// Sets the planes the move of `motion` starts with in `config`: the ground it stands on, turned
/// into render space by `tilt`, so a wall that leans over it never slides it down into the floor.
pub(super) fn plane(
    config: &mut MoveAndSlideConfig,
    motion: &Motion,
    (tilt, on_foot): (Quat, bool),
) {
    config.planes.clear();
    let ground = Dir3::new(tilt * motion.feet.normal).ok();
    if let Some(ground) = ground.filter(|_| motion.grounded && on_foot) {
        config.planes.push(ground);
    }
}

/// Returns where the body of `rider` stands after the move `moved`, which was wished `wished`
/// metres in render space: on top of a step it climbed, snapped down onto the ground within
/// `reach` metres, or where the move left it. A body off its feet (`reach` is none) stays where
/// the move left it. Also returns whether it climbed a step, and how far its eyes jumped in its
/// upright frame, which they let go of slowly: all of a step, only the height of a snap.
pub(super) fn placed(
    env: &Env,
    rider: &Rider,
    moved: &Moved,
    (wished, reach): (Vec3, Option<f32>),
) -> (Vec3, bool, Vec3) {
    let (collider, transform) = rider.pose;
    let out = moved.out.position;
    let Some(reach) = reach else {
        return (out, false, Vec3::ZERO);
    };
    let gap = rider.floor.map_or(0.0, |g| g.gap);
    let reached = Reach::of(&env.query, rider.pose, rider.filter, rider.tilt);
    let stepped = moved
        .steep
        .then(|| reached.climb((transform.translation, out), wished, gap));
    if let Some(to) = stepped.flatten() {
        return (to, true, rider.tilt.inverse() * (to - out));
    }
    let pose = (collider, out, transform.rotation);
    let up = rider.tilt * Vec3::Y;
    let at = snap(&env.query, pose, rider.tilt, rider.filter, reach)
        .or_else(|| env.bare((collider, transform.rotation)).snap(out, up))
        .unwrap_or(out);
    (at, false, Vec3::Y * (rider.tilt.inverse() * (at - out)).y)
}
