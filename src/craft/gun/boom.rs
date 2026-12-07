//! What a special round does where it lands beside its blow: the tissue of the part it struck, the
//! flecks of its colour it throws, and the burst of an explosive round or a shell, which strikes
//! every animal near, raises the dust of the ground and is friendly to nothing: it hurts the robot
//! that fired it and the robots of the others too. A blasting charge bursts the same way.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::ballistics::{TraceHits, TraceWorld};
use super::blast::{blast_blow, burst};
use super::fireball::fireball;
use super::flash::glare;
use super::load::Load;
use super::{BulletTracer, RobotStruck};
use crate::avatar::blow::Blow;
use crate::combat;
use crate::condition::luck;
use crate::effects::{Fling, Puff, Quake, Shock};
use crate::life::TissueKind;
use crate::player::Player;
use crate::render::CameraShake;
use crate::space::up;

/// Flecks the impact of a special round throws.
const FLECKS: u32 = 6;

/// Kilograms of the fragments of a burst, which set the push it gives a robot.
const FRAGMENTS: f32 = 0.5;

/// Linear RGB colour of the dust an explosion raises.
const DUST: [f32; 3] = [0.42, 0.38, 0.33];

/// How many times brighter than a muzzle the flash of a burst is, for each metre of its reach.
const BLAST_GLARE: f32 = 6.0;

/// Returns the shake a burst of `size` metres at `at` gives the camera: hard beside it, none past
/// eight times its reach.
fn shake(boom: &Boom, at: Vec3, size: f32) -> CameraShake {
    let far = boom
        .robot
        .single()
        .map_or(f32::MAX, |robot| robot.translation().distance(at));
    CameraShake {
        amount: (0.7 * (1.0 - far / (8.0 * size.max(0.1)))).clamp(0.0, 0.7),
        seconds: 0.45,
    }
}

/// What a special round writes where it lands, and the robot of this machine it may hurt.
#[derive(SystemParam)]
pub struct Boom<'w, 's> {
    /// The flecks of an impact.
    pub(super) flings: MessageWriter<'w, Fling>,
    /// The dust of an impact, and the dust and the ring an explosion lays on the ground.
    pub(super) quakes: MessageWriter<'w, Quake>,
    /// The fireball of an explosion.
    puffs: MessageWriter<'w, Puff>,
    /// The shake an explosion gives the camera.
    kicks: MessageWriter<'w, CameraShake>,
    /// Spawns the flash of an explosion.
    commands: Commands<'w, 's>,
    /// The blow a burst lands on the robot of this machine.
    blows: MessageWriter<'w, Blow>,
    /// The robot of this machine.
    robot: Query<'w, 's, &'static GlobalTransform, With<Player>>,
}

/// Returns the tissue of `part` of the animal `victim` and the mass of the animal, when it is drawn
/// on a living planet.
pub fn struck(world: &TraceWorld, (victim, part): (Entity, Entity)) -> Option<(TissueKind, f32)> {
    let beast = world.beasts.get(victim).ok()?;
    let index = beast.parts.iter().position(|p| *p == Some(part))?;
    let terrain = world.land.1.as_ref().map(|land| land.solid().terrain())?;
    let species = terrain
        .globe()
        .life()?
        .species
        .get(usize::from(beast.index))?;
    let tissue = species
        .tissues
        .get(usize::from(species.body.parts.get(index)?.tissue))?;
    Some((tissue.kind, species.history.mass))
}

/// Throws the flecks of the colour of the load of `tracer` from `at`, back along its way: nothing
/// for a plain round.
pub fn spray(boom: &mut Boom, at: Vec3, tracer: &BulletTracer) {
    let Some(colour) = tracer.load.hint() else {
        return;
    };
    let back = -tracer.vel.normalize_or(Vec3::NEG_Z);
    let (u, v) = back.any_orthonormal_pair();
    let seed = at.x.to_bits() ^ at.z.to_bits();
    for k in 0..FLECKS {
        let rx = luck(seed ^ k.wrapping_mul(0x9e37)) * 2.0 - 1.0;
        let ry = luck(seed ^ k.wrapping_mul(0x7f4a)) * 2.0 - 1.0;
        let way = (back + (u * rx + v * ry) * 0.6).normalize_or(back);
        boom.flings.write(Fling {
            at,
            velocity: way * (1.5 + luck(seed ^ k) * 1.5),
            radius: 0.02,
            colour,
            wet: true,
            tag: None,
            ground: None,
        });
    }
}

/// Hurts the robot of this machine when it stands within a burst of `radius` metres of `load` at
/// `at`.
fn singe(boom: &mut Boom, at: Vec3, (radius, load): (f32, Load)) {
    let Ok(robot) = boom.robot.single() else {
        return;
    };
    let away = robot.translation() - at;
    let joules = blast_blow(away.length(), radius, load).energy;
    if joules <= 0.0 {
        return;
    }
    boom.blows.write(Blow {
        at: robot.translation(),
        joules,
        cut: false,
        dir: away.normalize_or(Vec3::Y),
        momentum: (2.0 * FRAGMENTS * joules).sqrt(),
        by: None,
        kind: combat::Blow::Blast,
        parryable: false,
    });
}

/// Hurts the robots of the others that stand within a burst of `radius` metres of `load` at `at`,
/// through the network: each judges the blow on its own machine.
fn scorch(hits: &mut TraceHits, at: Vec3, (radius, load): (f32, Load)) {
    let Some(remotes) = hits.remotes.as_deref() else {
        return;
    };
    for (victim, track) in &remotes.robots {
        let Some(body) = track.puppet.and_then(|p| hits.puppets.get(p).ok()) else {
            continue;
        };
        let away = body.translation() - at;
        let joules = blast_blow(away.length(), radius, load).energy;
        if joules > 0.0 {
            hits.robots.write(RobotStruck {
                victim: *victim,
                body: body.translation(),
                at: body.translation(),
                dir: away.normalize_or(Vec3::Y),
                joules,
                cut: false,
                momentum: (2.0 * FRAGMENTS * joules).sqrt(),
                kind: combat::Blow::Blast,
            });
        }
    }
}

/// Marks a burst of `size` metres at `at`: the dust and the ring on the ground, its fireball, its
/// flash and the shake of the camera. Every machine draws the burst of a round, the one that fired
/// and the others; the flecks of its load are thrown apart, see [`spray`].
pub fn mark(world: &TraceWorld, boom: &mut Boom, at: Vec3, size: f32) {
    let ground = world
        .land
        .0
        .as_deref()
        .map_or(Vec3::Y, |anchor| up(anchor, at));
    boom.quakes.write(Quake {
        at,
        up: ground,
        size,
        colour: DUST,
        shock: Shock::Blast,
        ground: None,
    });
    let seed = at.x.to_bits() ^ at.y.to_bits() ^ at.z.to_bits();
    fireball(&mut boom.puffs, (at, ground), size, seed);
    glare(&mut boom.commands, at + ground * 0.5, BLAST_GLARE * size);
    let kick = shake(boom, at, size);
    boom.kicks.write(kick);
}

/// Bursts a blast of `radius` metres of `load` at `at`, set off by `by`: every animal near takes a
/// blow of it, the burst is marked, and every robot near is hurt.
pub fn boom(
    world: &TraceWorld,
    hits: &mut TraceHits,
    (at, by): (Vec3, Entity),
    (radius, load): (f32, Load),
) {
    let among = (&world.parts, &world.creatures);
    burst(among, at, (radius, by, load), &mut hits.hits);
    mark(world, &mut hits.boom, at, radius);
    singe(&mut hits.boom, at, (radius, load));
    scorch(hits, at, (radius, load));
}
