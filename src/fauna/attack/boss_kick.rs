//! The kick of the largest animal of a planet, a body with hind legs. It shifts its weight forward off
//! its hind legs, cocks them, then bucks them out: they strike a robot standing by its legs, to its
//! sides and behind it, as high as its hips, so a jump does not clear them. A robot in front is left to
//! the jaws, and one under the belly is inside the reach of the hooves: the answer is to get under it.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::area::{Ground, Skirt};
use super::boss::{BossCtx, Scene};
use super::boss_mind::BossMind;
use super::fight::brain::ground::felt;
use super::fight::tune::BOSS_WIND;
use super::force::{joules, meets};
use super::kinds::Kind;
use super::kit::tune::{KICK, KICK_CONE, KICK_REACH, KICK_STRIKE};
use super::ring::heard;
use super::span::Drawn;
use super::touch::{Rod, standing};
use crate::avatar::blow::Blow;
use crate::fauna::beast::Beast;
use crate::life::Species;
use crate::life::body::Body;
use crate::player::BODY_RADIUS;

/// Returns the wind-up, the kick and the rest in seconds of a kick, from the wind-up `base` and the
/// rest `open` of the size of the body: a short tell, never under the least wind-up of the largest
/// animal, which a player reacts to.
pub fn spans((base, open): (f32, f32)) -> (f32, f32, f32) {
    (
        (KICK.0 * base).clamp(BOSS_WIND.0, BOSS_WIND.1),
        KICK_STRIKE,
        KICK.1 * open,
    )
}

/// Returns the metres of the longest hind leg of `body`, 0 without one.
fn hind(body: &Body) -> f32 {
    let legs = body.legs.iter().filter(|leg| leg.rank > 0);
    legs.map(|leg| leg.lengths.iter().sum::<f32>())
        .fold(0.0, f32::max)
}

/// Returns the skirt a kick of the body `drawn` sweeps, its root at `root` facing the flat unit way
/// `facing`, on the ground at `floor`: round the line of its body from its girth out to its hooves
/// thrown [`KICK_REACH`] of the leg, up to [`KICK_REACH`] of its hip height.
pub fn reach(drawn: &Drawn, (root, facing): (Vec3, Vec2), floor: f32) -> Skirt {
    let (fore, aft, girth) = drawn.spine();
    let way = Vec3::new(facing.x, 0.0, facing.y);
    let ground = root.with_y(floor);
    let out = girth + KICK_REACH.0 * hind(drawn.body) + BODY_RADIUS;
    Skirt {
        from: ground + way * fore,
        to: ground - way * aft,
        reach: (girth, out),
        high: KICK_REACH.1 * drawn.body.height,
    }
}

/// Returns true when a kick of `drawn` on `ground` strikes a robot of hurtboxes `hurt`: its root at
/// `root`, facing the flat unit way `facing`. It strikes by the legs, to the sides and behind, past
/// [`KICK_CONE`] off straight ahead, and not under the belly.
pub fn kicks(ground: &Ground, drawn: &Drawn, (root, facing): (Vec3, Vec2), hurt: &[Rod]) -> bool {
    let middle = hurt.first().map_or(root, |r| 0.5 * (r.from + r.to));
    let side = facing.dot((middle - root).xz().normalize_or_zero()) < KICK_CONE;
    let skirt = reach(drawn, (root, facing), (ground.height)(root.xz()));
    side && ground.sweeps(&skirt, root.xz(), hurt)
}

/// Returns the blow of the hooves of `beast` of `species` on the robot of `scene`: thrown out from the
/// body at the speed a leg sweeps its reach in [`KICK_STRIKE`], a free blow, pushing it away.
fn hoof(ctx: &BossCtx, beast: &Beast, species: &Species, scene: &Scene) -> Blow {
    let speed = KICK_REACH.0 * hind(&species.body) / KICK_STRIKE;
    let away = (scene.robot_local - beast.motion.root.at).with_y(0.0);
    let mass = species.history.mass;
    Blow {
        at: scene.robot_render,
        joules: joules(Kind::Swipe, mass, speed),
        cut: false,
        dir: ctx.anchor.rotation_to_render(beast.spot.rot) * away.normalize_or(Vec3::Z),
        momentum: meets(Kind::Swipe, mass) * speed,
        by: None,
        kind: crate::combat::Blow::Blunt,
        parryable: false,
    }
}

/// Runs one frame of a [`super::boss_mind::BossSpecial::Kick`]: while the hooves are out they strike
/// the robot of this machine by the legs, once.
pub(super) fn step_kick(
    ctx: &mut BossCtx,
    (beast, mind): (&Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    if !mind.beat.striking(mind.timer) || mind.landed {
        return;
    }
    let (root, drawn) = (beast.motion.root.at, Drawn::of(beast, species));
    let facing = (beast.motion.root.turn * Vec3::NEG_Z)
        .xz()
        .normalize_or(Vec2::NEG_Y);
    let hurt = [standing(scene.robot_local)];
    if felt(beast, &ctx.terrain, |g| {
        kicks(g, &drawn, (root, facing), &hurt)
    }) {
        mind.landed = true;
        let blow = hoof(ctx, beast, species, scene);
        ctx.sounds.write(heard(Kind::Swipe, species, &blow));
        ctx.blows.write(blow);
    }
}
