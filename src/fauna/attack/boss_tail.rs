//! The tail a charging body swings round as it skids to a stop after its run. A robot that stepped
//! aside of the charge and stands by its flank or behind it, within the reach of its tail, is swept;
//! one in front of it is not. A body with no whole tail swings nothing. After a charge the answer is
//! to keep stepping away from its back half, not to stand beside it.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::area::Ground;
use super::boss::{BossCtx, Scene};
use super::boss_mind::BossMind;
use super::boss_pose::swung;
use super::fight::brain::ground::felt;
use super::force::{joules, meets};
use super::kinds::Kind;
use super::kit::tune::TAIL_SWING;
use super::ring::heard;
use super::span::Drawn;
use super::touch::{Rod, standing};
use super::tune::LASH;
use crate::avatar::blow::Blow;
use crate::fauna::beast::Beast;
use crate::life::Species;
use crate::player::{BODY_LENGTH, BODY_RADIUS};

/// Returns true when a tail `tail` metres long, swung by a body whose root is at `root` facing the
/// flat unit way `facing`, sweeps a robot of hurtboxes `hurt` on `ground`: within its reach, within
/// [`TAIL_SWING`] radians either side of straight behind, and seen past every rock.
pub fn lashes(ground: &Ground, (root, facing): (Vec3, Vec2), tail: f32, hurt: &[Rod]) -> bool {
    let apex = root + Vec3::Y * (0.5 * BODY_LENGTH + BODY_RADIUS);
    tail > 0.0 && ground.blasts((apex, -facing), (tail, TAIL_SWING.1), root.xz(), hurt)
}

/// Returns the blow of the tail of `beast` of `species`, `tail` metres long, on the robot of `scene`:
/// its tip sweeps twice [`LASH`] of its length in [`TAIL_SWING`] seconds, a free blow pushing it away.
fn whip(ctx: &BossCtx, (beast, species): (&Beast, &Species), tail: f32, scene: &Scene) -> Blow {
    let speed = 2.0 * LASH * tail / TAIL_SWING.0;
    let away = (scene.robot_local - beast.motion.root.at).with_y(0.0);
    let mass = species.history.mass;
    Blow {
        at: scene.robot_render,
        joules: joules(Kind::Sweep, mass, speed),
        cut: false,
        dir: ctx.anchor.rotation_to_render(beast.spot.rot) * away.normalize_or(Vec3::Z),
        momentum: meets(Kind::Sweep, mass) * speed,
        by: None,
        kind: crate::combat::Blow::Blunt,
        parryable: false,
    }
}

/// Runs one frame of the skid after the run of a charge: while the tail swings round it sweeps the
/// robot of this machine at its flank or behind, once, unless the run already struck it.
pub(super) fn swing_tail(
    ctx: &mut BossCtx,
    (beast, mind): (&Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    let whole = Kind::Sweep.can(species, beast.wits.broken);
    if mind.landed || !whole || swung(&mind.beat, mind.timer).is_none() {
        return;
    }
    let tail = Drawn::of(beast, species).tail();
    let root = beast.motion.root.at;
    let facing = (beast.motion.root.turn * Vec3::NEG_Z)
        .xz()
        .normalize_or(Vec2::NEG_Y);
    let hurt = [standing(scene.robot_local)];
    if felt(beast, &ctx.terrain, |g| {
        lashes(g, (root, facing), tail, &hurt)
    }) {
        mind.landed = true;
        let blow = whip(ctx, (beast, species), tail, scene);
        ctx.sounds.write(heard(Kind::Sweep, species, &blow));
        ctx.blows.write(blow);
    }
}
