//! The roar of the largest animal of a planet. It throws its head up and draws a breath, then thrusts
//! its head forward with its jaw wide and roars: the blast staggers a robot within [`ROAR_REACH`] body
//! lengths of its mouth, on every side, for about half a second, and harms nothing. A rock, a trunk
//! or the wall of a cave between the two stops it, and a dodge through it avoids it, as any blow.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::area::Ground;
use super::boss::{BossCtx, Scene};
use super::boss_acts::muzzle;
use super::boss_foe::growl;
use super::boss_mind::BossMind;
use super::fight::moves::tune::{ROAR, ROAR_REACH, ROAR_SHOVE};
use super::fight::tune::BOSS_WIND;
use super::slam::floor;
use super::touch::standing;
use crate::avatar::blow::Blow;
use crate::fauna::beast::Beast;
use crate::fauna::mind::ring::slot;
use crate::fauna::senses::tune::ROBOT_KG;
use crate::life::Species;

/// Returns the wind-up, the roar and the rest in seconds of a roar, from the wind-up `base` and the
/// rest `open` of the size of the body.
pub fn spans((base, open): (f32, f32)) -> (f32, f32, f32) {
    ((ROAR.0 * base).min(BOSS_WIND.1), ROAR.1, ROAR.2 * open)
}

/// Returns true when the roar of a body `length` metres long, from its mouth `apex` along the flat
/// unit `way`, its root at `from`, staggers a robot whose middle is at `robot`, on `ground`: within
/// its reach and seen past every rock, trunk and wall.
pub fn stuns(
    ground: &Ground,
    (apex, way): (Vec3, Vec2),
    (from, length): (Vec2, f32),
    robot: Vec3,
) -> bool {
    let cone = (ROAR_REACH.0 * length, ROAR_REACH.1);
    ground.blasts((apex, way), cone, from, &[standing(robot)])
}

/// Returns the blast of the roar of `beast` on the robot of `scene`: no energy, only the push of the
/// air, which staggers it, along the way the roar goes. A guard does not turn it aside.
fn blast(ctx: &BossCtx, beast: &Beast, mind: &BossMind, scene: &Scene) -> Blow {
    Blow {
        at: scene.robot_render,
        joules: 0.0,
        cut: false,
        dir: ctx.anchor.rotation_to_render(beast.spot.rot) * mind.target_dir,
        momentum: ROAR_SHOVE * ROBOT_KG,
        by: None,
        kind: crate::combat::Blow::Blunt,
        parryable: false,
    }
}

/// Runs one frame of a [`super::boss_mind::BossSpecial::Roar`]: once the wind-up is over the animal
/// roars, once, and the blast staggers the robot of this machine when it stands within its reach.
pub(super) fn step_roar(
    ctx: &mut BossCtx,
    (beast, mind): (&Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    if mind.timer < mind.beat.wind || mind.sent {
        return;
    }
    mind.sent = true;
    growl(ctx, beast, species, scene.rung);
    let height = |p: Vec2| floor(beast, &ctx.terrain, p);
    let free = |way: Vec2| beast.wits.mind.solid[slot(way)];
    let ground = Ground {
        height: &height,
        free: &free,
        cave: beast.cave.as_ref(),
    };
    let mouth = (muzzle(&beast.motion, &species.body), mind.target_dir.xz());
    let from = (beast.motion.root.at.xz(), species.body.length);
    if stuns(&ground, mouth, from, scene.robot_local) {
        mind.landed = true;
        let blow = blast(ctx, beast, mind, scene);
        ctx.blows.write(blow);
    }
}
