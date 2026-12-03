//! The fight of the largest animal of a planet: its combos (see `super::boss_plan`), and how each of
//! its own attacks runs through its wind-up, its strike and its rest. The body makes the gesture of
//! the attack all along, and stands where it is while it winds up and rests, so the player reads the
//! attack off the animal itself.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::Dead;
use super::boss_acts::{fire_spit, step_stomp};
use super::boss_charge::{slow, step_charge};
use super::boss_foe::{Foes, growl};
pub use super::boss_mind::{BossMind, BossSpecial};
use super::boss_plan::{next, said, stand};
use super::boss_pounce::step_pounce;
use super::boss_quake::step_quake;
use super::boss_roar::step_roar;
use super::brace::dip;
use super::fight::Rhythm;
use super::fight::moves::fits::blocked;
use super::fight::tune::CUT_REST;
use super::span::Drawn;
use super::timing::Attacking;
use crate::audio::{Impact, Sound};
use crate::effects::Fling;
use crate::fauna::Frozen;
use crate::fauna::beast::Beast;
use crate::fauna::motion::brace::Brace;
use crate::fauna::shelter::Struck;
use crate::fauna::tune::MAX_STEP;
use crate::life::{Rung, Species};
use crate::settings::{Persistent, Settings};
use crate::space::Anchor;
use crate::wind::Thickness;
use crate::world::Terrain;

/// What the attacks of the largest animals read and write.
#[derive(SystemParam)]
pub struct BossCtx<'w, 's> {
    /// Spawns the ring of dust of a stomp and the globs of a spit, and starts its moves.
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
    pub(super) blows: Struck<'w, 's>,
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
    /// The swings it tells, and how hard the fights of this player are.
    pub(super) rhythm: Rhythm<'w>,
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
    pub(super) rung: Rung,
    /// Gravity of the planet, in metres per second squared.
    pub(super) gravity: f32,
    /// The middle of the robot in the frame of the animal.
    pub(super) robot_local: Vec3,
    /// The middle of the robot in render space.
    pub(super) robot_render: Vec3,
    /// The robot the attack goes for: the robot of another player, or nothing for the local one, and
    /// its middle in the frame of the animal. The attack aims at it; it strikes only the local robot.
    pub(super) foe: (Option<Entity>, Vec3),
    /// True when that robot stands inside the habitat of the base, where no attack starts on it.
    pub(super) sheltered: bool,
    /// True when this machine steers the animal: it alone starts an attack and moves the body.
    pub(super) owned: bool,
    /// Seconds of the frame.
    pub(super) dt: f32,
}

/// Living, unfrozen animals.
type Alive = (Without<Dead>, Without<Frozen>);

/// One of the largest animals, its mind, and the move it is making.
type Boss = (
    Entity,
    &'static mut Beast,
    &'static mut BossMind,
    Option<&'static Attacking>,
);

/// One of the largest animals as a frame moves it: its entity, its body, its mind and its move.
pub(super) type Fighting<'a> = (
    Entity,
    &'a mut Beast,
    &'a mut BossMind,
    Option<&'a Attacking>,
);

/// Runs one frame of the fight of every living animal that has one, after the ordinary attacks, so
/// the gesture of its attack holds the body.
pub fn think(mut ctx: BossCtx, mut bosses: Query<Boss, Alive>) {
    let globe = ctx.terrain.globe().clone();
    let (Some(life), Some(robot_render)) = (globe.life(), ctx.foes.robot()) else {
        return;
    };
    let dt = ctx.time.delta_secs().min(MAX_STEP);
    let robot_planet = ctx.anchor.to_frame(robot_render);
    for (entity, mut beast, mut mind, attacking) in &mut bosses {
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
            sheltered: ctx.blows.shelter.covers(at),
            owned: ctx.foes.steers(beast.lead.key()),
            dt,
        };
        let fighting = (entity, &mut *beast, &mut *mind, attacking);
        drive(&mut ctx, fighting, species, &scene);
        pose(&mut beast, &mind, (species.body.length, scene.foe.1));
    }
}

/// Moves the fight of one animal of `species` on a frame: it runs the attack it is in, or goes on with
/// its combo, and growls as it starts an attack and when it is first badly hurt. Then it takes the
/// stand its fight asks.
fn drive(
    ctx: &mut BossCtx,
    (entity, beast, mind, attacking): Fighting,
    species: &Species,
    scene: &Scene,
) {
    let hurt = mind.check_enrage(beast.wits.health.share());
    mind.plan.watch(scene.foe.1, scene.dt);
    if mind.active.is_some() {
        step_special(ctx, (entity, &mut *beast, &mut *mind), species, scene);
    } else {
        next(
            ctx,
            (entity, &mut *beast, &mut *mind, attacking),
            species,
            scene,
        );
    }
    if hurt || (mind.active.is_some() && !mind.voiced) {
        mind.voiced = true;
        growl(ctx, beast, species, scene.rung);
    }
    stand((beast, species.body.length), mind, attacking, scene);
}

/// Runs the part of `special` of `beast` of `species` that this frame of `scene` holds: the feet of a
/// stomp and a quake, the run of a charge while it is `running`, the globs of a spit once `thrown`,
/// the blast of a roar and the leap of a pounce.
fn act(
    ctx: &mut BossCtx,
    (beast, mind): (&mut Beast, &mut BossMind),
    (species, scene): (&Species, &Scene),
    (special, running, thrown): (BossSpecial, bool, bool),
) {
    match special {
        BossSpecial::Stomp => step_stomp(ctx, (&*beast, mind), species, scene),
        BossSpecial::Charge if running => step_charge(ctx, (beast, mind), species, scene),
        BossSpecial::Spit if thrown => fire_spit(ctx, (&*beast, mind), species, scene),
        BossSpecial::Roar => step_roar(ctx, (&*beast, mind), species, scene),
        BossSpecial::Quake => step_quake(ctx, (&*beast, mind), species, scene),
        BossSpecial::Pounce => step_pounce(ctx, (beast, mind), species, scene),
        _ => {}
    }
}

/// Moves the attack of the animal `entity` on a frame and tells each of its phases. Outside the run
/// of a charge or the leap of a pounce, and once a run meets a cliff or a solid thing (see
/// [`blocked`]), its feet bring it to a stop and keep it there. The attack ends when its rest is
/// over, or after [`CUT_REST`] of it when its combo goes on.
fn step_special(
    ctx: &mut BossCtx,
    (entity, beast, mind): (Entity, &mut Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    mind.timer += scene.dt;
    let Some(special) = mind.active else {
        return;
    };
    let (t, beat) = (mind.timer, mind.beat);
    let leaps = matches!(special, BossSpecial::Charge | BossSpecial::Pounce);
    let ahead = Drawn::of(beast, species).fore();
    let running = leaps && beat.striking(t) && !blocked(beast, mind.target_dir.xz(), ahead);
    if !running && scene.owned {
        beast.motion.root.vel.at = slow(beast.motion.root.vel.at, scene.gravity, scene.dt);
        beast.motion.root.vel.vel = Vec3::ZERO;
    }
    ctx.rhythm.tell(said(entity, mind, special));
    let thrown = t >= beat.wind + beat.strike && !mind.sent;
    let flags = (special, running, thrown);
    act(ctx, (beast, mind), (species, scene), flags);
    let rest = if mind.plan.combo.is_some() {
        CUT_REST
    } else {
        1.0
    };
    if t >= beat.wind + beat.strike + rest * beat.rest {
        mind.finish(ctx.rhythm.grit());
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
