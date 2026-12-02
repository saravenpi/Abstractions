//! What each boss special does when its windup ends: a slam sends a wave over the ground, a barrage
//! throws bolts from the head at where the robot stands, and a charge strikes what the body of the
//! boss runs into. Each harms only through what the player sees: the ring, the bolts, the body.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::boss::BossCtx;
use super::boss_fx::{rumble, spawn_barrage};
use super::boss_mind::{BossMind, BossSpecial};
use super::touch::gap;
use super::tune::{CONTACT, RAM, RAMPAGE, WAVE_REACH};
use super::wave::{self, Wave};
use crate::avatar::blow::Blow;
use crate::fauna::beast::Beast;
use crate::life::body::{Body, PartKind};
use crate::life::{Reaction, Species};

/// Sends the wave of a [`BossSpecial::SeismicSlam`] out from under `beast`, with the sound of the
/// stamp at `boss_render`.
pub(super) fn fire_slam(
    ctx: &mut BossCtx,
    (beast, mind): (&Beast, &mut BossMind),
    species: &Species,
    boss_render: Vec3,
) {
    rumble(&mut ctx.sounds, boss_render, 1500.0);
    mind.landed = true;
    let wave = Wave {
        spot: beast.spot,
        centre: beast.motion.root.at.xz(),
        radius: 0.0,
        reach: WAVE_REACH * species.body.length,
        struck: false,
    };
    let assets = (&mut *ctx.meshes, &mut *ctx.materials);
    wave::spawn(&mut ctx.commands, assets, wave);
}

/// Returns where the bolts of `beast` leave its `body`, in its frame: its head as it is drawn, or
/// over its hips for a body with no head.
fn muzzle(beast: &Beast, body: &Body) -> Vec3 {
    let head = body.parts.iter().position(|p| p.kind == PartKind::Head);
    let pose = beast.motion.pose(body);
    let high = beast.motion.root.at + Vec3::Y * 0.9 * body.height;
    head.and_then(|i| pose.get(i))
        .map_or(high, |placed| placed.0)
}

/// Throws the bolts of a [`BossSpecial::BioBarrage`] from the head of `beast` at the robot at
/// `robot_local` in its frame, tinted by the reaction of its main tissue.
pub(super) fn fire_barrage(
    ctx: &mut BossCtx,
    (beast, mind): (&Beast, &mut BossMind),
    species: &Species,
    robot_local: Vec3,
) {
    mind.landed = true;
    let gravity = ctx.terrain.globe().gravity() as f32;
    let reaction = species
        .tissues
        .first()
        .map_or(Reaction::Inert, |t| t.reaction);
    let arc = (beast.spot, muzzle(beast, &species.body), robot_local);
    let load = (
        mind.barrage_count(),
        reaction,
        species.history.mass,
        gravity,
    );
    let assets = (&mut *ctx.meshes, &mut *ctx.materials);
    spawn_barrage(&mut ctx.commands, assets, arc, load);
}

/// Returns true when a part of `beast`, as its `body` is drawn now, is within a hand of a robot whose
/// middle is at `robot` in its frame.
fn rams(beast: &Beast, body: &Body, robot: Vec3) -> bool {
    let pose = beast.motion.pose(body);
    gap(body, &pose, robot, |_| true) <= CONTACT
}

/// Drives a [`BossSpecial::RampageCharge`]: the boss sprints along the way it locked, strikes the
/// robot once when its body runs into it, then stands still and open.
pub(super) fn step_charge(
    ctx: &mut BossCtx,
    (beast, mind): (&mut Beast, &mut BossMind),
    species: &Species,
    (robot_local, robot_render): (Vec3, Vec3),
) {
    let ran = mind.timer - BossSpecial::RampageCharge.windup();
    let running = ran < RAMPAGE.1;
    let pace = if running {
        species.history.speed * RAMPAGE.0
    } else {
        0.0
    };
    beast.motion.root.vel.at = mind.target_dir * pace;
    beast.motion.root.vel.vel = Vec3::ZERO;
    if !running || mind.landed || !rams(beast, &species.body, robot_local) {
        return;
    }
    mind.landed = true;
    let away = ctx.anchor.rotation_to_render(beast.spot.rot) * mind.target_dir;
    rumble(&mut ctx.sounds, robot_render, 1400.0);
    ctx.blows.write(Blow {
        at: robot_render,
        joules: RAM.0,
        cut: false,
        dir: away,
        momentum: RAM.1,
    });
}
