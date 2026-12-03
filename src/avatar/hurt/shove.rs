//! Shove: a blow on the robot pushes it and may stagger it. The impulse is the momentum of the blow
//! over the mass of the robot, added to its velocity through the controller, and a [`Reel`] leans the
//! body of the robot, laying it down when it loses its footing.

use bevy::math::{DQuat, DVec3, Vec2};
use bevy::prelude::*;

use super::super::blow::Blow;
use super::super::own::Own;
use super::super::strike::{Held, Strike};
use super::dodge::Dodging;
use super::judge::{Defence, Verdict};
use super::stagger::{Reel, capacity, guarded, impulse, reel};
use crate::fauna::senses::tune::ROBOT_KG;
use crate::player::{Motion, Player};
use crate::settings::{Combat, Persistent, Settings};
use crate::space::{Anchor, up};

/// Returns the share of a blow the guard takes from its push after `verdict`, the one the harm
/// reads: the share of a block, nothing for a blow that landed in full.
pub fn braced(verdict: Verdict) -> Option<f32> {
    match verdict {
        Verdict::Blocked(share) => Some(share),
        _ => None,
    }
}

/// Returns the push `dir` in the frame of the body as the right and ahead of it, for the body `placed`.
fn local_push(placed: &GlobalTransform, dir: Vec3) -> Vec3 {
    placed.rotation().inverse() * dir
}

/// Returns `dir`, a direction in render space, as a horizontal direction in the upright frame of a
/// body at `at`: the frame the controller keeps the velocity in.
pub fn upright(anchor: &Anchor, at: Vec3, dir: Vec3) -> Vec3 {
    let normal = up(anchor, at).as_dvec3().normalize();
    let frame = DQuat::from_rotation_arc(DVec3::Y, normal).as_quat();
    let local = frame.inverse() * dir;
    Vec3::new(local.x, 0.0, local.z).normalize_or_zero()
}

/// Shoves the local robot by every blow that landed on it: its velocity grows by the impulse along the
/// blow, cut by a guard that blocked it as the harm judged it, and its body staggers or falls by the
/// impulse over what its stance absorbs. A blow its defence dodged or parried does not push it.
pub fn shove(
    mut blows: MessageReader<Blow>,
    (anchor, own, settings): (Res<Anchor>, Own, Option<Res<Persistent<Settings>>>),
    mut players: Query<(&Transform, &mut Motion), With<Player>>,
    bodies: Query<(&GlobalTransform, &Strike, Option<&Held>, Option<&Dodging>)>,
    mut commands: Commands,
) {
    let Some((player, body)) = own.body() else {
        return;
    };
    let (Ok((at, mut motion)), Ok((placed, strike, held, dodge))) =
        (players.get_mut(player), bodies.get(body))
    else {
        return;
    };
    let parry = settings
        .map_or(Combat::Normal, |s| s.gameplay.combat)
        .parry();
    let defence = Defence::of(Some(strike), held, dodge, parry);
    for blow in blows.read() {
        let local = local_push(placed, blow.dir);
        let verdict = defence.against(blow.parryable).verdict(local);
        if verdict.spares() {
            continue;
        }
        let share = braced(verdict);
        let speed = guarded(impulse(blow.momentum, ROBOT_KG), share);
        let flat = upright(&anchor, at.translation, blow.dir);
        motion.velocity += flat * speed;
        let stance = capacity(motion.crouch, share.is_some());
        let push = Vec2::new(local.x, -local.z);
        if let Some(reel) = reel(speed, stance, push) {
            commands.entity(body).insert(reel);
        }
    }
}

/// Ages the stagger of every body and lets it go once it is over.
pub fn recover(time: Res<Time>, mut commands: Commands, mut reeling: Query<(Entity, &mut Reel)>) {
    for (body, mut reel) in &mut reeling {
        reel.age += time.delta_secs();
        if reel.age >= reel.time {
            commands.entity(body).remove::<Reel>();
        }
    }
}
