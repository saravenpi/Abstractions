//! The pounce of the largest animal of a planet. It crouches, then leaps at where the robot is going,
//! as far as its legs throw it and its landing allows: never onto ground it cannot reach, under a roof
//! lower than its arc, or past a rock it felt. It lands on its forefeet, and the disc of ground under
//! it strikes a robot on it.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::area::{Disc, Ground};
use super::boss::{BossCtx, Scene};
use super::boss_acts::{thump, tread};
use super::boss_mind::BossMind;
use super::fight::moves::Move;
use super::fight::moves::fits::{leap, run};
use super::fight::moves::tune::{POUNCE, POUNCE_DISC};
use super::fight::tune::{BOSS_WIND, LEAD};
use super::kinds::Kind;
use super::kit::tune::FELL;
use super::ring::heard;
use super::slam::floor;
use super::span::Drawn;
use super::touch::standing;
use crate::avatar::blow::Blow;
use crate::fauna::beast::Beast;
use crate::fauna::mind::ring::slot;
use crate::fauna::senses::tune::ROBOT_KG;
use crate::life::Species;

/// Returns the wind-up, the flight and the rest in seconds of a pounce by a body `length` metres long
/// under `gravity`, from the wind-up `base` and the rest `open` of its size: the flight is the one of
/// a leap (see [`Move::spans`]).
pub fn spans((length, gravity): (f32, f32), (base, open): (f32, f32)) -> (f32, f32, f32) {
    let flight = Move::Leap.spans(length, gravity).1.unwrap_or_default();
    ((POUNCE.0 * base).min(BOSS_WIND.1), flight, POUNCE.1 * open)
}

/// Returns the metres along the ground a pounce of the body `drawn`, its root at `root`, covers
/// toward `aim` under `gravity` on `ground`: as far as `aim`, at most the arc of its leap, onto ground
/// it can land on, else only as far as clear ground runs.
pub fn reach(ground: &Ground, drawn: &Drawn, (root, aim): (Vec3, Vec2), gravity: f32) -> f32 {
    let length = drawn.body.length;
    let gap = aim - root.xz();
    let way = gap.normalize_or_zero();
    let metres = gap.length().min(Move::Leap.travel(length, gravity));
    let to = root.xz() + way * metres;
    if leap(ground, (root, to), (drawn, gravity)) {
        metres
    } else {
        run(ground, (root.xz(), way), (metres, length))
    }
}

/// Starts the flight of the pounce of `beast` of `species`: its way toward where the robot of `scene`
/// is going, and its pace over the ground, from how far it may go that way.
fn launch(ctx: &BossCtx, (beast, mind): (&Beast, &mut BossMind), species: &Species, scene: &Scene) {
    let height = |p: Vec2| floor(beast, &ctx.terrain, p);
    let free = |way: Vec2| beast.wits.mind.solid[slot(way)];
    let ground = Ground {
        height: &height,
        free: &free,
        cave: beast.cave.as_ref(),
    };
    let aim = (scene.foe.1 + mind.plan.drift * LEAD).xz();
    let drawn = Drawn::of(beast, species);
    let metres = reach(&ground, &drawn, (beast.motion.root.at, aim), scene.gravity);
    let way = aim - beast.motion.root.at.xz();
    mind.target_dir = Vec3::new(way.x, 0.0, way.y).normalize_or(mind.target_dir);
    mind.pace = metres / mind.beat.strike.max(1e-3);
    mind.sent = true;
}

/// Lands the pounce of `beast` of `species`: the ground thumps under its forefeet, and the disc of
/// ground under it strikes the robot of `scene` when it stands on it and bowls it over (see [`FELL`]).
fn touch_down(
    ctx: &mut BossCtx,
    (beast, mind): (&Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    let root = beast.motion.root.at;
    thump(ctx, (beast, species), (root, scene.gravity));
    let height = |p: Vec2| floor(beast, &ctx.terrain, p);
    let free = |way: Vec2| beast.wits.mind.solid[slot(way)];
    let ground = Ground {
        height: &height,
        free: &free,
        cave: beast.cave.as_ref(),
    };
    let disc = Disc {
        centre: root.with_y(height(root.xz())),
        radius: POUNCE_DISC * species.body.length,
    };
    if mind.landed || !ground.shakes(&disc, root.xz(), &[standing(scene.robot_local)]) {
        return;
    }
    mind.landed = true;
    let trod = tread(ctx, beast, species, scene);
    let blow = Blow {
        momentum: trod.momentum.max(FELL * ROBOT_KG),
        ..trod
    };
    ctx.sounds.write(heard(Kind::Trample, species, &blow));
    ctx.blows.write(blow);
}

/// Runs one frame of a [`super::boss_mind::BossSpecial::Pounce`]: at the end of the wind-up it sets
/// its pace, through its flight the body flies along its way at that pace, and as the flight ends it
/// lands.
pub(super) fn step_pounce(
    ctx: &mut BossCtx,
    (beast, mind): (&mut Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    let (t, beat) = (mind.timer, mind.beat);
    if t >= beat.wind && !mind.sent {
        launch(ctx, (&*beast, &mut *mind), species, scene);
    }
    if beat.striking(t) && scene.owned {
        beast.motion.root.vel.at = mind.target_dir * mind.pace;
        beast.motion.root.vel.vel = Vec3::ZERO;
    }
    let down = beat.wind + beat.strike;
    if t >= down && t - scene.dt < down {
        touch_down(ctx, (&*beast, &mut *mind), species, scene);
    }
}
