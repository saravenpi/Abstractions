//! The run of a charge. The body starts along the way it faces, gains speed as fast as its feet grip,
//! and turns toward the robot only as fast as that grip allows at its speed, so a robot that steps
//! aside late is missed. It strikes what its head, its horns or its chest run into, once, and its
//! feet kick up the ground it runs over.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::boss::{BossCtx, Scene};
use super::boss_dust::{Burst, count, ground_colour, throw};
use super::boss_mind::BossMind;
use super::force::{joules, meets};
use super::kinds::Kind;
use super::limbs::Broken;
use super::ring::heard;
use super::touch::{carries, gap};
use super::tune::{CLOD, CONTACT, FLECKS, GRIP, RAM_SLOW, STRIDE, TURN_MOST};
use crate::avatar::blow::Blow;
use crate::fauna::beast::Beast;
use crate::fauna::motion::Motion;
use crate::life::Species;
use crate::life::body::{Body, Feature, FeatureKind};

/// Returns the most radians per second a body running at `speed` metres per second turns under
/// `gravity`: its feet push sideways with at most [`GRIP`] of its weight, so the faster it runs the
/// wider its turn, and never more than [`TURN_MOST`].
pub fn turn_limit(speed: f32, gravity: f32) -> f32 {
    (GRIP * gravity.max(0.0) / speed.max(1e-3)).min(TURN_MOST)
}

/// Returns the flat unit way `way` turned toward `want` about the vertical by at most `most` radians.
pub fn steer(way: Vec3, want: Vec3, most: f32) -> Vec3 {
    let from = way.with_y(0.0).normalize_or(Vec3::NEG_Z);
    let to = want.with_y(0.0).normalize_or(from);
    let angle = from.cross(to).y.atan2(from.dot(to));
    let most = most.max(0.0);
    Quat::from_rotation_y(angle.clamp(-most, most)) * from
}

/// Returns `speed` after `dt` seconds of running flat out under `gravity`: the feet push with at most
/// [`GRIP`] of the weight, up to the speed `top`.
pub fn quicken(speed: f32, top: f32, gravity: f32, dt: f32) -> f32 {
    (speed + GRIP * gravity.max(0.0) * dt).min(top.max(0.0))
}

/// Returns the velocity `vel` after `dt` seconds of the feet braking it under `gravity`, with at most
/// [`GRIP`] of the weight: it shortens and never turns back.
pub fn slow(vel: Vec3, gravity: f32, dt: f32) -> Vec3 {
    let speed = vel.length();
    if speed <= 1e-4 {
        return Vec3::ZERO;
    }
    vel * ((speed - GRIP * gravity.max(0.0) * dt).max(0.0) / speed)
}

/// Returns true when the head, the horns or the chest of `body`, drawn as `motion` poses it now and
/// not `broken`, is within a hand of a robot whose middle is at `robot` in its frame.
pub fn rams(motion: &Motion, body: &Body, broken: Broken, robot: Vec3) -> bool {
    let pose = motion.pose(body);
    let strikes = |i: usize| carries(Kind::Charge, body, i) && !broken.has(i);
    gap(body, &pose, robot, strikes) <= CONTACT
}

/// Kicks up the ground under `beast` once a stride, backward and up, in the colour of that ground.
fn kick(ctx: &mut BossCtx, beast: &Beast, mind: &BossMind, dt: f32) {
    let strides = |t: f32| (t / STRIDE).floor();
    if strides(mind.timer) == strides(mind.timer - dt) {
        return;
    }
    let pos = beast.spot.planet(beast.motion.root.at);
    let turn = ctx.anchor.rotation_to_render(beast.spot.rot);
    let dust = Burst {
        at: ctx.anchor.to_render(pos),
        up: turn * (Vec3::Y - 0.5 * mind.target_dir).normalize(),
        speed: 0.4 * mind.pace,
        radius: CLOD,
        colour: ground_colour(&ctx.terrain, pos),
        wet: false,
    };
    let flecks = count(FLECKS.1, ctx.calm());
    throw(&mut ctx.flings, &dust, flecks);
}

/// Runs one frame of the run of a charge: the first sets the body off along the way it faces, then
/// each turns it toward the robot within [`turn_limit`], quickens it, and strikes the robot once when
/// the head end runs into it at more than [`RAM_SLOW`].
pub(super) fn step_charge(
    ctx: &mut BossCtx,
    (beast, mind): (&mut Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    let root = &mut beast.motion.root;
    if !mind.sent {
        mind.sent = true;
        mind.target_dir = (root.turn * Vec3::NEG_Z)
            .with_y(0.0)
            .normalize_or(mind.target_dir);
        mind.pace = root.vel.at.xz().length();
    }
    let most = turn_limit(mind.pace, scene.gravity) * scene.dt;
    mind.target_dir = steer(mind.target_dir, scene.foe.1 - root.at, most);
    let top = super::fight::top(species, scene.gravity) * beast.wits.health.pace();
    mind.pace = quicken(mind.pace, top, scene.gravity, scene.dt);
    if scene.owned {
        root.vel.at = mind.target_dir * mind.pace;
        root.vel.vel = Vec3::ZERO;
    }
    kick(ctx, beast, mind, scene.dt);
    let hits = rams(
        &beast.motion,
        &species.body,
        beast.wits.broken,
        scene.robot_local,
    );
    if mind.landed || mind.pace < RAM_SLOW || !hits {
        return;
    }
    mind.landed = true;
    let blow = ram(ctx, (&*beast, &*mind), species, scene.robot_render);
    ctx.sounds.write(heard(Kind::Charge, species, &blow));
    ctx.blows.write(blow);
}

/// Returns the blow of the head end of `beast` of `species` on a robot at render position `robot`, at
/// the speed it runs at: the energy and the momentum the robot takes as a free body, as from any
/// animal that charges, and a cut when it has horns.
fn ram(ctx: &BossCtx, (beast, mind): (&Beast, &BossMind), species: &Species, robot: Vec3) -> Blow {
    let horned = species
        .body
        .features
        .iter()
        .any(|f: &Feature| f.kind == FeatureKind::Horn);
    Blow {
        at: robot,
        joules: joules(Kind::Charge, species.history.mass, mind.pace),
        cut: horned,
        dir: ctx.anchor.rotation_to_render(beast.spot.rot) * mind.target_dir,
        momentum: meets(Kind::Charge, species.history.mass) * mind.pace,
        by: None,
        kind: [crate::combat::Blow::Blunt, crate::combat::Blow::Pierce][usize::from(horned)],
        parryable: false,
    }
}
