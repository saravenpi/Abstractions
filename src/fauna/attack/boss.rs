//! Multi-phase boss AI: when a boss starts a special, which one, and how it runs through its windup,
//! its blow and its rest, with a Phase 2 enrage below 50% health. The body makes the gesture of the
//! special all along, so the player reads it off the boss itself.

use bevy::ecs::system::SystemParam;
use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::Dead;
use super::boss_acts::{fire_barrage, fire_slam, step_charge};
use super::boss_fx::rumble;
pub use super::boss_mind::{BossMind, BossSpecial};
use super::brace::hold;
use super::timing::Attacking;
use super::tune::WAVE_REACH;
use crate::audio::{AudioCue, Impact};
use crate::avatar::blow::Blow;
use crate::fauna::Frozen;
use crate::fauna::beast::Beast;
use crate::fauna::senses::Stance;
use crate::fauna::tune::MAX_STEP;
use crate::life::Species;
use crate::player::Player;
use crate::space::Anchor;
use crate::world::Terrain;

/// World context read and written by the boss special-attack system.
#[derive(SystemParam)]
pub struct BossCtx<'w, 's> {
    /// Spawns the wave of a slam and the bolts of a barrage.
    pub(super) commands: Commands<'w, 's>,
    /// Frame clock.
    time: Res<'w, Time>,
    /// The planet the bosses stand on.
    pub(super) terrain: Res<'w, Terrain>,
    /// Current render anchor.
    pub(super) anchor: Res<'w, Anchor>,
    /// The local robot.
    robot: Query<'w, 's, &'static Transform, With<Player>>,
    /// Meshes of the wave and the bolts.
    pub(super) meshes: ResMut<'w, Assets<Mesh>>,
    /// Materials of the wave and the bolts.
    pub(super) materials: ResMut<'w, Assets<StandardMaterial>>,
    /// Blows on the local robot.
    pub(super) blows: MessageWriter<'w, Blow>,
    /// Sounds of the slams, the charges and the enrage.
    pub(super) sounds: MessageWriter<'w, Impact>,
    /// The cue of the enrage.
    cues: MessageWriter<'w, AudioCue>,
}

/// Living, unfrozen boss beasts.
type Alive = (Without<Dead>, Without<Frozen>);

/// A boss, its mind, and whether it is making an ordinary attack.
type Boss = (&'static mut Beast, &'static mut BossMind, Has<Attacking>);

/// Selects the next boss special from horizontal distance `dist` and `length`: a slam when its wave
/// reaches the robot, a charge within a run, a barrage past that.
pub fn pick_special(dist: f32, length: f32) -> BossSpecial {
    if dist <= WAVE_REACH * length {
        BossSpecial::SeismicSlam
    } else if dist <= 28.0 + length {
        BossSpecial::RampageCharge
    } else {
        BossSpecial::BioBarrage
    }
}

/// Runs one frame of multi-phase boss AI for every living boss beast, after the ordinary attacks, so
/// the gesture of a special holds the body.
pub fn think(mut ctx: BossCtx, mut bosses: Query<Boss, Alive>) {
    let globe = ctx.terrain.globe().clone();
    let (Some(life), Some(robot_pos)) =
        (globe.life(), ctx.robot.single().ok().map(|t| t.translation))
    else {
        return;
    };
    let dt = ctx.time.delta_secs().min(MAX_STEP);
    let robot_planet = ctx.anchor.to_frame(robot_pos);
    for (mut beast, mut mind, attacking) in &mut bosses {
        let Some(species) = life.species.get(usize::from(beast.index)) else {
            continue;
        };
        let at = beast.spot.planet(beast.motion.root.at);
        let boss_render = ctx.anchor.to_render(at);
        if mind.check_enrage(beast.wits.health.share()) {
            rumble(&mut ctx.sounds, boss_render, 1200.0);
            ctx.cues.write(AudioCue::Land(1.0));
        }
        let robot_local = beast.spot.local(robot_planet);
        if mind.active.is_none() {
            let who = (&*beast, attacking);
            maybe_start(&mut mind, who, species, (robot_local, dt));
        } else {
            let scene = (robot_local, robot_pos, boss_render, dt);
            step_special(&mut ctx, (&mut beast, &mut mind), species, scene);
        }
        pose(&mut beast, &mind, (species.body.length, robot_local));
    }
}

/// Counts down the cooldown and starts a special when the boss is engaged, makes no ordinary attack
/// and the robot, at `robot_local` in its frame, is within range.
fn maybe_start(
    mind: &mut BossMind,
    (beast, attacking): (&Beast, bool),
    species: &Species,
    (robot_local, dt): (Vec3, f32),
) {
    mind.special_cd = (mind.special_cd - dt).max(0.0);
    let gap = robot_local - beast.motion.root.at;
    let (dist, length) = (gap.xz().length(), species.body.length);
    let engaged = matches!(beast.wits.stance, Stance::Attack | Stance::Threaten);
    if attacking || !engaged || mind.special_cd > 0.0 || dist > 60.0 + length {
        return;
    }
    let way = gap.with_y(0.0).normalize_or(Vec3::NEG_Z);
    mind.begin(pick_special(dist, length), way);
}

/// Advances the active special: its windup, then the wave of a slam or the bolts of a barrage sent
/// once, or the run of a charge, then its end when its time is up.
fn step_special(
    ctx: &mut BossCtx,
    (beast, mind): (&mut Beast, &mut BossMind),
    species: &Species,
    (robot_local, robot_render, boss_render, dt): (Vec3, Vec3, Vec3, f32),
) {
    mind.timer += dt;
    let Some(special) = mind.active else {
        return;
    };
    let thrown = mind.timer >= special.windup();
    let fresh = thrown && !mind.landed;
    let boss = (&*beast, &mut *mind);
    match special {
        BossSpecial::SeismicSlam if fresh => fire_slam(ctx, boss, species, boss_render),
        BossSpecial::BioBarrage if fresh => fire_barrage(ctx, boss, species, robot_local),
        BossSpecial::RampageCharge if thrown => {
            let places = (robot_local, robot_render);
            step_charge(ctx, (&mut *beast, &mut *mind), species, places);
        }
        _ => {}
    }
    if mind.timer >= special.length() {
        mind.finish();
    }
}

/// Holds the body of `beast`, `length` metres long, in the gesture of the special its `mind` is in,
/// its head thrown at the robot at `foe` in its frame. A boss in no special is left as it is.
fn pose(beast: &mut Beast, mind: &BossMind, (length, foe): (f32, Vec3)) {
    if let Some(special) = mind.active {
        let gesture = special.gesture(mind.timer);
        hold(beast, Some(&gesture), (length, foe));
    }
}
