//! The crush of the largest animal of a planet, a body on front and hind legs over a tonne half. It
//! rises tall on its legs, then sits down hard: its belly comes down on the ground under it and
//! crushes a robot there, a jump or not, since the belly falls from higher than any jump lifts the
//! robot. A low ring of dust then runs out from the edge of the belly, which a jump clears. Its
//! answer is to run out from under it while it rises; it stays down a long while after.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::area::{Ground, Skirt};
use super::boss::{BossCtx, Scene};
use super::boss_acts::thump;
use super::boss_mind::BossMind;
use super::fight::brain::ground::felt;
use super::fight::moves::beat::fall;
use super::fight::tune::BIG_WIND;
use super::force::{joules, meets};
use super::kinds::Kind;
use super::kit::tune::{CRUSH, CRUSH_RING, SIT};
use super::ring::heard;
use super::span::Drawn;
use super::touch::{Rod, standing};
use super::tune::FALL;
use super::wave::{self, Wave};
use crate::avatar::blow::Blow;
use crate::fauna::beast::Beast;
use crate::life::Species;
use crate::life::body::PartKind;

/// Returns the wind-up, the fall and the rest in seconds of a crush by a body `length` metres long
/// under `gravity`, from the wind-up `base` and the rest `open`
/// of its size: it winds up at least as long as its belly takes to fall, within [`BIG_WIND`], and
/// strikes as it falls.
pub fn spans((length, gravity): (f32, f32), (base, open): (f32, f32)) -> (f32, f32, f32) {
    let drop = fall(SIT.1 * belly(length), gravity);
    let wind = (CRUSH.0 * base).max(drop).min(BIG_WIND);
    (wind, drop.clamp(FALL.0, FALL.1), CRUSH.1 * open)
}

/// Returns the metres over the ground the belly of a body `length` metres long hangs at rest: a third
/// of its length, the hip height of a body on legs half as long as it is.
fn belly(length: f32) -> f32 {
    length / 3.0
}

/// Returns the skirt of the belly of the body `drawn`, its root at `root` facing the flat unit way
/// `facing`, on the ground at `floor`: the line under its torso, from its chest to its
/// rump, as wide as the body is thick, and as high as the belly falls from.
pub fn under(drawn: &Drawn, (root, facing): (Vec3, Vec2), floor: f32) -> Skirt {
    let torso = |p: &crate::life::body::Part| p.kind == PartKind::Torso;
    let chest = drawn.most(torso, |r| r.radius - r.from.z.min(r.to.z));
    let rump = drawn.most(torso, |r| r.radius + r.from.z.max(r.to.z));
    let (_, _, girth) = drawn.spine();
    let way = Vec3::new(facing.x, 0.0, facing.y);
    let ground = root.with_y(floor);
    Skirt {
        from: ground + way * chest.max(girth),
        to: ground - way * rump.max(girth),
        reach: (0.0, girth),
        high: SIT.1 * belly(drawn.body.length),
    }
}

/// Returns true when the belly of `drawn` crushes a robot of hurtboxes `hurt` on `ground`: its root at
/// `root`, facing the flat unit way `facing`.
pub fn crushes(ground: &Ground, drawn: &Drawn, (root, facing): (Vec3, Vec2), hurt: &[Rod]) -> bool {
    let skirt = under(drawn, (root, facing), (ground.height)(root.xz()));
    ground.sweeps(&skirt, root.xz(), hurt)
}

/// Returns the blow of the belly of `beast` of `species` on the robot of `scene`, pressed down: it
/// lands at the speed of its fall, with all its mass, as the ground holds the robot under it.
fn press(ctx: &BossCtx, (beast, species): (&Beast, &Species), scene: &Scene) -> Blow {
    let speed = (2.0 * scene.gravity.max(0.0) * SIT.1 * belly(species.body.length)).sqrt();
    let mass = species.history.mass;
    Blow {
        at: scene.robot_render,
        joules: joules(Kind::Trample, mass, speed),
        cut: false,
        dir: ctx.anchor.rotation_to_render(beast.spot.rot) * Vec3::NEG_Y,
        momentum: meets(Kind::Trample, mass) * speed,
        by: None,
        kind: crate::combat::Blow::Blunt,
        parryable: false,
    }
}

/// Runs one frame of a [`super::boss_mind::BossSpecial::Crush`]: as its strike ends the belly lands,
/// crushes the robot of `scene` under it, once, thumps the ground and sends its low ring out.
pub(super) fn step_crush(
    ctx: &mut BossCtx,
    (beast, mind): (&Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    let down = mind.beat.wind + mind.beat.strike;
    if mind.timer < down || mind.sent {
        return;
    }
    mind.sent = true;
    let (root, drawn) = (beast.motion.root.at, Drawn::of(beast, species));
    let facing = (beast.motion.root.turn * Vec3::NEG_Z)
        .xz()
        .normalize_or(Vec2::NEG_Y);
    let hurt = [standing(scene.robot_local)];
    let hit = felt(beast, &ctx.terrain, |g| {
        crushes(g, &drawn, (root, facing), &hurt)
    });
    if hit {
        mind.landed = true;
        let blow = press(ctx, (beast, species), scene);
        ctx.sounds.write(heard(Kind::Trample, species, &blow));
        ctx.blows.write(blow);
    }
    let colour = thump(ctx, (beast, species), (root, scene.gravity));
    let girth = drawn.spine().2;
    let reach = (girth, girth + CRUSH_RING * species.body.length);
    let ring = Wave::low(beast.spot, root.xz(), reach, mind.landed);
    wave::spawn(
        &mut ctx.commands,
        (&mut *ctx.meshes, &mut *ctx.materials),
        ring,
        colour,
    );
}
