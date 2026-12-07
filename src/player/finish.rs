//! Where a body ends its step: the ground plane its move starts with, the step it climbs, and
//! how far under it the snap looks for the ground and pulls it down.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::climb::{MANTLE, Reach, STEP_UP};
use super::controller::Motion;
use super::env::{Env, Moved};
use super::ground::snap;
use super::ride::Rider;
use super::stand::touch;
use super::walk::Step;

/// Returns how far under a body moving as `motion` the snap looks for the ground: nowhere off its
/// feet (`on_foot` false, swimming or in the air), `reach` metres when it stood on the ground on
/// the last step (`was`), and only one frame of its fall on the `step` when it lands, see
/// [`touch`], so a landing is never pulled down from higher than the fall itself would have
/// taken it. Also returns whether it pulls itself up onto a ledge of hide it runs into: on foot,
/// in the air and not swimming, see [`MANTLE`].
pub(super) fn snapping(
    motion: &Motion,
    (was, on_foot): (bool, bool),
    (reach, step): (f32, &Step),
) -> (Option<f32>, bool) {
    let footed = motion.grounded && !motion.swimming && on_foot;
    let clambers = on_foot && !motion.grounded && !motion.swimming;
    let snap = footed.then(|| if was { reach } else { touch(motion, step) });
    (snap, clambers)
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
/// the move left it, but one that `clambers` pulls itself up onto a ledge of the hide of an animal
/// it ran into, see [`snapping`]. Also returns whether it climbed, and how far
/// its eyes jumped in its upright frame, which they let go of slowly: all of a climb, only the
/// height of a snap.
pub(super) fn placed(
    env: &Env,
    rider: &Rider,
    moved: &Moved,
    (wished, (reach, clambers)): (Vec3, (Option<f32>, bool)),
) -> (Vec3, bool, Vec3) {
    let (collider, transform) = rider.pose;
    let out = moved.out.position;
    let lift = match reach {
        Some(_) => (rider.floor.map_or(0.0, |g| g.gap), STEP_UP),
        None => (0.0, MANTLE),
    };
    let climbs = moved.steep && (reach.is_some() || clambers && moved.hide);
    let reached = Reach::of(&env.query, rider.pose, rider.filter, rider.tilt);
    let stepped = climbs.then(|| reached.climb((transform.translation, out), wished, lift));
    if let Some(to) = stepped.flatten() {
        return (to, true, rider.tilt.inverse() * (to - out));
    }
    let Some(reach) = reach else {
        return (out, false, Vec3::ZERO);
    };
    let pose = (collider, out, transform.rotation);
    let up = rider.tilt * Vec3::Y;
    let at = snap(&env.query, pose, rider.tilt, rider.filter, reach)
        .or_else(|| env.bare((collider, transform.rotation)).snap(out, up))
        .unwrap_or(out);
    (at, false, Vec3::Y * (rider.tilt.inverse() * (at - out)).y)
}
