//! What a stomp and a spit do. A stomp strikes what its forefeet come down on, then the ground where
//! they land throws up dust and sends a ring of it out. A spit throws its globs from the mouth, as it
//! is drawn, at where the robot stands. Each harms only through what the player sees: the feet, the
//! ring, the globs.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::boss::{BossCtx, Scene};
use super::boss_arc::{aimed, muzzle_speed};
use super::boss_dust::{Burst, count, ground_colour, throw, thud};
use super::boss_fx::{spawn_spit, spit_of};
use super::boss_mind::BossMind;
use super::force::{contact, joules, meets};
use super::kinds::Kind;
use super::limbs::Broken;
use super::ring::heard;
use super::touch::{carries, gap, rod};
use super::tune::{CLOD, FLECKS, GLOB, TREAD, WAVE_REACH};
use super::wave::{self, Wave};
use crate::avatar::blow::Blow;
use crate::fauna::beast::Beast;
use crate::fauna::motion::Motion;
use crate::fauna::motion::brace::pawed;
use crate::life::Species;
use crate::life::blood::drag;
use crate::life::body::{Body, PartKind};

/// Returns true when a front leg of `body`, drawn as `motion` poses it now and not `broken`, is
/// within [`TREAD`] of a robot whose middle is at `robot` in its frame.
pub fn treads(motion: &Motion, body: &Body, broken: Broken, robot: Vec3) -> bool {
    let pose = motion.pose(body);
    let strikes = |i: usize| carries(Kind::Swipe, body, i) && !broken.has(i);
    gap(body, &pose, robot, strikes) <= TREAD
}

/// Returns the middle of where the front feet of `body` are as `motion` holds them, in its frame, or
/// its root for a body with no front legs.
pub fn forefeet(motion: &Motion, body: &Body) -> Vec3 {
    let front = body.legs.iter().zip(&motion.feet);
    let front = front.filter(|(leg, _)| leg.rank == 0);
    let (sum, feet) = front.fold((Vec3::ZERO, 0.0), |(sum, feet), (leg, foot)| {
        let reach: f32 = leg.lengths.iter().sum();
        (sum + pawed(motion, leg, foot.at, reach), feet + 1.0)
    });
    if feet > 0.0 {
        sum / feet
    } else {
        motion.root.at
    }
}

/// Returns where the spit of a body leaves it, in its frame: the end of its head, as `motion` draws
/// it, that is farthest along the way it faces, or over its hips for a body with no head.
pub fn muzzle(motion: &Motion, body: &Body) -> Vec3 {
    let ahead = motion.root.turn * Vec3::NEG_Z;
    let head = body.parts.iter().position(|p| p.kind == PartKind::Head);
    let pose = motion.pose(body);
    let drawn = head.and_then(|i| Some(rod(body.parts.get(i)?, *pose.get(i)?)));
    drawn.map_or(motion.root.at + Vec3::Y * 0.9 * body.height, |r| {
        let tip = if (r.to - r.from).dot(ahead) > 0.0 {
            r.to
        } else {
            r.from
        };
        tip + ahead * r.radius
    })
}

/// Returns the blow of a forefoot of `beast` of `species` on the robot of `scene`: the leg comes down
/// at the speed the reared front falls to, and the robot takes it as a free body.
pub(super) fn tread(ctx: &BossCtx, beast: &Beast, species: &Species, scene: &Scene) -> Blow {
    let fall = contact(
        Kind::Trample,
        (f32::MAX, 0.0),
        (species.body.length, scene.gravity),
    );
    let ahead = (beast.motion.root.turn * Vec3::NEG_Z).with_y(0.0);
    let down = (ahead.normalize_or_zero() - Vec3::Y).normalize();
    Blow {
        at: scene.robot_render,
        joules: joules(Kind::Swipe, species.history.mass, fall),
        cut: false,
        dir: ctx.anchor.rotation_to_render(beast.spot.rot) * down,
        momentum: meets(Kind::Swipe, species.history.mass) * fall,
        by: None,
        kind: crate::combat::Blow::Blunt,
        parryable: false,
    }
}

/// Thumps the ground under `feet`, in the frame of `beast` of `species`, under `gravity`: the thud of
/// the ground and clods of it thrown up in its own colour, which it returns.
pub(super) fn thump(
    ctx: &mut BossCtx,
    (beast, species): (&Beast, &Species),
    (feet, gravity): (Vec3, f32),
) -> [f32; 3] {
    let pos = beast.spot.planet(feet);
    let (at, colour) = (ctx.anchor.to_render(pos), ground_colour(&ctx.terrain, pos));
    let length = species.body.length;
    let fall = contact(Kind::Trample, (f32::MAX, 0.0), (length, gravity));
    let weight = species.history.mass * Kind::Swipe.share();
    let shake = joules(Kind::Swipe, species.history.mass, fall);
    ctx.sounds.write(thud(at, shake, (weight, false)));
    let dust = Burst {
        at,
        up: ctx.anchor.rotation_to_render(beast.spot.rot) * Vec3::Y,
        speed: 0.6 * fall,
        radius: CLOD,
        colour,
        wet: false,
    };
    let flecks = count(FLECKS.0, ctx.calm());
    throw(&mut ctx.flings, &dust, flecks);
    colour
}

/// Lands the forefeet of `beast` of `species`: the ground thumps (see [`thump`]) and a ring of its
/// dust runs out from there, starting `start` of its reach out. A robot the feet already `struck` is
/// not struck again by the ring.
pub(super) fn land(
    ctx: &mut BossCtx,
    beast: &Beast,
    species: &Species,
    (gravity, struck, start): (f32, bool, f32),
) {
    let feet = forefeet(&beast.motion, &species.body);
    let colour = thump(ctx, (beast, species), (feet, gravity));
    let reach = WAVE_REACH * species.body.length;
    let ring = Wave {
        spot: beast.spot,
        centre: feet.xz(),
        radius: start * reach,
        reach,
        struck,
    };
    let assets = (&mut *ctx.meshes, &mut *ctx.materials);
    wave::spawn(&mut ctx.commands, assets, ring, colour);
}

/// Runs one frame of a [`super::boss_mind::BossSpecial::Stomp`]: while the forefeet come down they
/// strike the robot they touch, once, and when they land the ground answers, once.
pub(super) fn step_stomp(
    ctx: &mut BossCtx,
    (beast, mind): (&Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    let (t, beat) = (mind.timer, mind.beat);
    let under = || {
        let broken = beast.wits.broken;
        treads(&beast.motion, &species.body, broken, scene.robot_local)
    };
    if beat.striking(t) && !mind.landed && under() {
        mind.landed = true;
        let blow = tread(ctx, beast, species, scene);
        ctx.sounds.write(heard(Kind::Trample, species, &blow));
        ctx.blows.write(blow);
    }
    if t >= beat.wind + beat.strike && !mind.sent {
        mind.sent = true;
        land(ctx, beast, species, (scene.gravity, mind.landed, 0.0));
    }
}

/// Throws the globs of a [`super::boss_mind::BossSpecial::Spit`] from the mouth of `beast` at the
/// robot of `scene`, at the speed its size gives a spit and aimed through the air of the planet, in
/// the colour of its own spit.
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
    let vel = aimed(from, scene.foe.1, air, muzzle_speed(length, scene.gravity));
    let load = (mind.globs(), radius, scene.gravity, spit_of(species));
    let assets = (&mut *ctx.meshes, &mut *ctx.materials);
    spawn_spit(&mut ctx.commands, assets, (beast.spot, from, vel), load);
}
