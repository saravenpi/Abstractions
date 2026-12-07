//! The volley of a spit. The animal throws its globs from its mouth, as it is drawn, at where the robot
//! will be when they come down: the middle glob leads the way the robot moves by its flight, the others
//! fall short of that and past it along its way and spread across the line of the throw, and every
//! second glob of three flies the high arc and lands late. A robot that runs on, stops or turns back
//! each meets a glob; one that puts a rock or a trunk between is spared, since a glob ends on what it
//! meets. Each glob strikes only what it touches and leaves a puddle where it lands.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::boss::{BossCtx, Scene};
use super::boss_acts::muzzle;
use super::boss_arc::{aimed, flight, muzzle_speed};
use super::boss_fx::{spawn_spit, spit_of};
use super::boss_mind::BossMind;
use super::kit::tune::{VOLLEY_LEAD, VOLLEY_MOST, VOLLEY_SPREAD};
use super::tune::GLOB;
use crate::fauna::beast::Beast;
use crate::life::Species;
use crate::life::blood::drag;

/// Returns the velocity that throws a glob from `from` at `speed` so that, with no air, it comes down
/// on `to` under `gravity`, on the higher of the two arcs: it climbs and falls steeply, and lands late.
/// A place out of range gets the 45 degree throw, which falls short of it.
pub fn lob_high(from: Vec3, to: Vec3, gravity: f32, speed: f32) -> Vec3 {
    let gap = to - from;
    let (far, high) = (gap.xz().length().max(0.1), gap.y);
    let (v2, g) = (speed * speed, gravity.max(1e-3));
    let root = v2 * v2 - g * (g * far * far + 2.0 * high * v2);
    let slope = if root >= 0.0 {
        (v2 + root.sqrt()) / (g * far)
    } else {
        1.0
    };
    let angle = slope.atan();
    let flat = gap.with_y(0.0).normalize_or(Vec3::NEG_Z);
    flat * speed * angle.cos() + Vec3::Y * speed * angle.sin()
}

/// Returns the velocity of the high arc from `from` at `speed` to come down near `to` in `air` (the
/// gravity and the drag per metre), aimed past `to` by as much as the air makes it fall short.
fn aimed_high(from: Vec3, to: Vec3, air: (f32, f32), speed: f32) -> Vec3 {
    let first = lob_high(from, to, air.0, speed);
    let fell = flight(from, first, air, &|_| to.y);
    let short = (to - fell).with_y(0.0);
    lob_high(from, to + short, air.0, speed)
}

/// Returns where glob `i` of a volley of `count` thrown from `from` comes down, at a robot at `foe`
/// moving at `drift`, `time` seconds of flight ahead: the middle one where the robot will be, the
/// others [`VOLLEY_SPREAD`] of that lead short or past it, and its metres across the line of the throw.
pub fn target(
    (i, count): (usize, usize),
    (from, foe, drift): (Vec3, Vec3, Vec3),
    time: f32,
) -> Vec3 {
    let k = i as f32 - 0.5 * (count.max(1) as f32 - 1.0);
    let ahead = drift.with_y(0.0) * time * (VOLLEY_LEAD + VOLLEY_SPREAD.0 * k);
    let line = (foe - from).with_y(0.0);
    let across = Vec3::new(-line.z, 0.0, line.x).normalize_or_zero();
    foe + ahead + across * VOLLEY_SPREAD.1 * k
}

/// Returns the velocity of glob `i` of a volley of `count`, thrown from `from` at `speed` in `air`, at
/// a robot at `foe` moving at `drift`: on the high arc for every second glob of three, else on the low
/// one, aimed at its [`target`] by the time its arc takes to get there.
pub fn throw_of(
    (i, count): (usize, usize),
    (from, foe, drift): (Vec3, Vec3, Vec3),
    (air, speed): ((f32, f32), f32),
) -> Vec3 {
    let arc = |to: Vec3| {
        if i % 3 == 1 {
            aimed_high(from, to, air, speed)
        } else {
            aimed(from, to, air, speed)
        }
    };
    let first = arc(foe);
    let time = (foe - from).xz().length() / first.xz().length().max(0.1);
    arc(target((i, count), (from, foe, drift), time))
}

/// Throws the globs of a [`super::boss_mind::BossSpecial::Spit`] from the mouth of `beast` at the
/// robot of `scene` and where it is going, at the speed its size gives a spit and aimed through the
/// air of the planet, in the colour of its own spit.
pub(super) fn fire_spit(
    ctx: &mut BossCtx,
    (beast, mind): (&Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    mind.sent = true;
    let length = species.body.length;
    let radius = (GLOB.0 * length).clamp(GLOB.1, GLOB.2);
    let thick = ctx.air.as_deref().map_or(1.0, |air| air.0);
    let air = (scene.gravity, drag(radius, thick));
    let from = muzzle(&beast.motion, &species.body);
    let shot = (air, muzzle_speed(length, scene.gravity));
    let count = mind.globs().min(VOLLEY_MOST);
    let mut throws = [Vec3::ZERO; VOLLEY_MOST];
    for (i, throw) in throws.iter_mut().take(count).enumerate() {
        *throw = throw_of((i, count), (from, scene.foe.1, mind.plan.drift), shot);
    }
    let load = (radius, scene.gravity, spit_of(species));
    let assets = (&mut *ctx.meshes, &mut *ctx.materials);
    spawn_spit(
        &mut ctx.commands,
        assets,
        (beast.spot, from, &throws[..count]),
        load,
    );
}
