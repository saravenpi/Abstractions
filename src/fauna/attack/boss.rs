//! The fight of the largest animal of a planet: when it starts one of its three attacks, which one,
//! and how the attack runs through its wind-up, its strike and its rest. The body makes the gesture of
//! the attack all along, and stands where it is while it winds up and rests, so the player reads the
//! attack off the animal itself.

use bevy::ecs::system::SystemParam;
use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::Dead;
use super::boss_acts::{fire_spit, step_stomp};
use super::boss_arc::range;
use super::boss_charge::{slow, step_charge};
use super::boss_foe::{Foes, growl};
pub use super::boss_mind::{BossMind, BossSpecial};
use super::brace::dip;
use super::timing::Attacking;
use super::tune::{CHARGE_FAR, SPIT_NEAR, WAVE_REACH};
use crate::audio::{Impact, Sound};
use crate::avatar::blow::Blow;
use crate::effects::Fling;
use crate::fauna::Frozen;
use crate::fauna::beast::Beast;
use crate::fauna::motion::brace::Brace;
use crate::fauna::senses::Stance;
use crate::fauna::tune::MAX_STEP;
use crate::life::{Rung, Species};
use crate::settings::{Persistent, Settings};
use crate::space::Anchor;
use crate::wind::Thickness;
use crate::world::Terrain;

/// What the attacks of the largest animals read and write.
#[derive(SystemParam)]
pub struct BossCtx<'w, 's> {
    /// Spawns the ring of dust of a stomp and the globs of a spit.
    pub(super) commands: Commands<'w, 's>,
    /// Frame clock.
    time: Res<'w, Time>,
    /// The planet the animals stand on.
    pub(super) terrain: Res<'w, Terrain>,
    /// Current render anchor.
    pub(super) anchor: Res<'w, Anchor>,
    /// The robots an attack can go for, and which animals another machine steers.
    pub(super) foes: Foes<'w, 's>,
    /// Meshes of the ring and the globs.
    pub(super) meshes: ResMut<'w, Assets<Mesh>>,
    /// Materials of the ring and the globs.
    pub(super) materials: ResMut<'w, Assets<StandardMaterial>>,
    /// Blows on the local robot.
    pub(super) blows: MessageWriter<'w, Blow>,
    /// Sounds of the feet and the body that land.
    pub(super) sounds: MessageWriter<'w, Impact>,
    /// The growl of an animal that winds up.
    pub(super) calls: MessageWriter<'w, Sound>,
    /// The dust its feet throw up.
    pub(super) flings: MessageWriter<'w, Fling>,
    /// How thick the air of the planet is, which slows a spit.
    pub(super) air: Option<Res<'w, Thickness>>,
    /// The settings, for the one that asks for less motion.
    pub(super) settings: Option<Res<'w, Persistent<Settings>>>,
}

impl BossCtx<'_, '_> {
    /// Returns true when the settings ask for less motion: the bursts of dust are then thinner.
    pub(super) fn calm(&self) -> bool {
        let settings = self.settings.as_deref();
        settings.is_some_and(|settings| settings.gameplay.reduce_motion)
    }
}

/// What one animal reads of the frame: the planet, the robot and the time.
#[derive(Debug, Clone, Copy)]
pub(super) struct Scene {
    /// How far life went on the planet, which gives the animal its voice.
    rung: Rung,
    /// Gravity of the planet, in metres per second squared.
    pub(super) gravity: f32,
    /// The middle of the robot in the frame of the animal.
    pub(super) robot_local: Vec3,
    /// The middle of the robot in render space.
    pub(super) robot_render: Vec3,
    /// The robot the attack goes for: the robot of another player, or nothing for the local one, and
    /// its middle in the frame of the animal. The attack aims at it; it strikes only the local robot.
    pub(super) foe: (Option<Entity>, Vec3),
    /// True when this machine steers the animal: it alone starts an attack and moves the body.
    pub(super) owned: bool,
    /// Seconds of the frame.
    pub(super) dt: f32,
    /// True when the animal is making an ordinary attack.
    attacking: bool,
}

/// Living, unfrozen animals.
type Alive = (Without<Dead>, Without<Frozen>);

/// One of the largest animals, its mind, and whether it is making an ordinary attack.
type Boss = (&'static mut Beast, &'static mut BossMind, Has<Attacking>);

/// Returns the attack an animal `length` metres long starts on a robot `dist` metres off along the
/// ground, among those its body is `able` to make: a stomp when its ring of dust reaches the robot, a
/// charge within a run, a spit within the range of its spit, or nothing.
pub fn pick_special(
    dist: f32,
    length: f32,
    able: impl Fn(BossSpecial) -> bool,
) -> Option<BossSpecial> {
    let near = dist <= WAVE_REACH * length;
    let wanted = [
        (near, BossSpecial::Stomp),
        (!near && dist <= CHARGE_FAR + length, BossSpecial::Charge),
        (dist <= SPIT_NEAR * range(length), BossSpecial::Spit),
    ];
    let mut fit = wanted
        .into_iter()
        .filter(|&(fits, special)| fits && able(special));
    fit.next().map(|(_, special)| special)
}

/// Runs one frame of the fight of every living animal that has one, after the ordinary attacks, so
/// the gesture of its attack holds the body.
pub fn think(mut ctx: BossCtx, mut bosses: Query<Boss, Alive>) {
    let globe = ctx.terrain.globe().clone();
    let (Some(life), Some(robot_render)) = (globe.life(), ctx.foes.robot()) else {
        return;
    };
    let dt = ctx.time.delta_secs().min(MAX_STEP);
    let robot_planet = ctx.anchor.to_frame(robot_render);
    for (mut beast, mut mind, attacking) in &mut bosses {
        let Some(species) = life.species.get(usize::from(beast.index)) else {
            continue;
        };
        let here = ctx
            .anchor
            .to_render(beast.spot.planet(beast.motion.root.at));
        let (foe, at) = ctx.foes.pick(&mind, here, robot_render);
        let scene = Scene {
            rung: life.rung,
            gravity: globe.gravity() as f32,
            robot_local: beast.spot.local(robot_planet),
            robot_render,
            foe: (foe, beast.spot.local(ctx.anchor.to_frame(at))),
            owned: ctx.foes.steers(beast.lead.key()),
            dt,
            attacking,
        };
        drive(&mut ctx, (&mut *beast, &mut *mind), species, &scene);
        pose(&mut beast, &mind, (species.body.length, scene.foe.1));
    }
}

/// Moves the fight of one animal of `species` on a frame: it waits and starts an attack, or runs the
/// one it is in, and growls as it starts one and when it is first badly hurt.
fn drive(
    ctx: &mut BossCtx,
    (beast, mind): (&mut Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    let was = mind.active;
    let hurt = mind.check_enrage(beast.wits.health.share());
    if was.is_none() {
        maybe_start(&mut *mind, &*beast, species, scene);
    } else {
        step_special(ctx, (&mut *beast, &mut *mind), species, scene);
    }
    if hurt || (mind.active.is_some() && !mind.voiced) {
        mind.voiced = true;
        growl(ctx, &*beast, species, scene.rung);
    }
}

/// Counts down the wait and, on the machine that steers the animal, starts an attack when it is
/// engaged, makes no ordinary attack and its body has one that fits how far the robot it goes for is.
/// The other machines start the attack when they are told of it ([`super::boss_told::boss_hear`]).
fn maybe_start(mind: &mut BossMind, beast: &Beast, species: &Species, scene: &Scene) {
    mind.special_cd = (mind.special_cd - scene.dt).max(0.0);
    let gap = scene.foe.1 - beast.motion.root.at;
    let (dist, length) = (gap.xz().length(), species.body.length);
    let engaged = matches!(beast.wits.stance, Stance::Attack | Stance::Threaten);
    if !scene.owned || scene.attacking || !engaged || mind.special_cd > 0.0 {
        return;
    }
    let able = |special: BossSpecial| special.can(species, beast.wits.broken);
    if let Some(special) = pick_special(dist, length, able) {
        let way = gap.with_y(0.0).normalize_or(Vec3::NEG_Z);
        mind.begin(special, way, special.beat(species, scene.gravity));
        mind.foe = scene.foe.0;
    }
}

/// Moves the attack of the animal on a frame. Outside the run of a charge its feet bring it to a
/// stop and keep it there. A stomp strikes as its feet come down, a charge as it runs, and a spit
/// leaves the mouth once, when the head is thrown; the attack ends when its rest is over.
fn step_special(
    ctx: &mut BossCtx,
    (beast, mind): (&mut Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    mind.timer += scene.dt;
    let Some(special) = mind.active else {
        return;
    };
    let (t, beat) = (mind.timer, mind.beat);
    let running = special == BossSpecial::Charge && beat.striking(t);
    if !running && scene.owned {
        beast.motion.root.vel.at = slow(beast.motion.root.vel.at, scene.gravity, scene.dt);
        beast.motion.root.vel.vel = Vec3::ZERO;
    }
    let thrown = t >= beat.wind + beat.strike && !mind.sent;
    match special {
        BossSpecial::Stomp => step_stomp(ctx, (&*beast, &mut *mind), species, scene),
        BossSpecial::Charge if running => {
            step_charge(ctx, (&mut *beast, &mut *mind), species, scene);
        }
        BossSpecial::Spit if thrown => fire_spit(ctx, (&*beast, &mut *mind), species, scene),
        _ => {}
    }
    if t >= beat.length() {
        mind.finish();
    }
}

/// Holds the body of `beast`, `length` metres long, in the gesture of the attack its `mind` is in,
/// its head thrown at the robot at `foe` in its frame. An animal in no such attack is left as it is.
fn pose(beast: &mut Beast, mind: &BossMind, (length, foe): (f32, Vec3)) {
    let Some(special) = mind.active else {
        return;
    };
    let held = Brace {
        dip: dip(beast, foe),
        ..special.brace(&mind.beat, mind.timer, length)
    };
    if beast.motion.brace != held {
        beast.motion.brace = held;
    }
}
