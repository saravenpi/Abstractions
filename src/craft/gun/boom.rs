//! What a special round does where it lands beside its blow: the tissue of the part it struck, the
//! flecks of its colour it throws, and the burst of an explosive round or a shell, which strikes
//! every animal near, raises the dust of the ground and is friendly to nothing: it hurts the robot
//! that fired it and the robots of the others too.

use abstractions_net::wire::Blow as Told;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::BulletTracer;
use super::ballistics::{TraceHits, TraceWorld};
use super::blast::{blast_blow, burst};
use crate::avatar::blow::Blow;
use crate::combat;
use crate::condition::luck;
use crate::effects::{Fling, Quake, Shock};
use crate::life::TissueKind;
use crate::net::hooks;
use crate::player::Player;
use crate::space::up;

/// Flecks the impact of a special round throws.
const FLECKS: u32 = 6;

/// Kilograms of the fragments of a burst, which set the push it gives a robot.
const FRAGMENTS: f32 = 0.5;

/// Linear RGB colour of the dust an explosion raises.
const DUST: [f32; 3] = [0.42, 0.38, 0.33];

/// What a special round writes where it lands, and the robot of this machine it may hurt.
#[derive(SystemParam)]
pub struct Boom<'w, 's> {
    /// The flecks of an impact.
    flings: MessageWriter<'w, Fling>,
    /// The dust and the ring an explosion lays on the ground.
    quakes: MessageWriter<'w, Quake>,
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
    let terrain = world.land.1.as_deref()?;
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
        });
    }
}

/// Hurts the robot of this machine when it stands within the burst of `tracer` at `at`.
fn singe(boom: &mut Boom, at: Vec3, tracer: &BulletTracer) {
    let Ok(robot) = boom.robot.single() else {
        return;
    };
    let away = robot.translation() - at;
    let joules = blast_blow(away.length(), tracer.blast, tracer.load).energy;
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

/// Hurts the robots of the others that stand within the burst of `tracer` at `at`, through the
/// network: each judges the blow on its own machine.
fn scorch(hits: &mut TraceHits, at: Vec3, tracer: &BulletTracer) {
    let (Some(remotes), Some(link)) = (hits.remotes.as_deref(), hits.link.as_deref_mut()) else {
        return;
    };
    for (victim, track) in &remotes.robots {
        let Some(body) = track.puppet.and_then(|p| hits.puppets.get(p).ok()) else {
            continue;
        };
        let away = body.translation() - at;
        let joules = blast_blow(away.length(), tracer.blast, tracer.load).energy;
        if joules > 0.0 {
            hooks::send_blow(
                link,
                Told {
                    victim: *victim,
                    at: [0.0; 3],
                    joules,
                    cut: false,
                    dir: away.normalize_or(Vec3::Y).to_array(),
                    momentum: (2.0 * FRAGMENTS * joules).sqrt(),
                    kind: combat::Blow::Blast.code(),
                },
            );
        }
    }
}

/// Marks the burst of the round of `tracer` at `at`: the dust and the ring on the ground, its boom
/// and the flecks of its load. Every machine draws it, the one that fired and the others.
pub fn mark(world: &TraceWorld, boom: &mut Boom, at: Vec3, tracer: &BulletTracer) {
    let ground = world
        .land
        .0
        .as_deref()
        .map_or(Vec3::Y, |anchor| up(anchor, at));
    boom.quakes.write(Quake {
        at,
        up: ground,
        size: tracer.blast,
        colour: DUST,
        shock: Shock::Blast,
    });
    spray(boom, at, tracer);
}

/// Bursts the round of `tracer` at `at`, fired by `by`: every animal near takes a blow of its load,
/// the burst is marked, and every robot near is hurt.
pub fn boom(
    world: &TraceWorld,
    hits: &mut TraceHits,
    (at, by): (Vec3, Entity),
    tracer: &BulletTracer,
) {
    let among = (&world.parts, &world.creatures);
    burst(among, at, (tracer.blast, by, tracer.load), &mut hits.hits);
    mark(world, &mut hits.boom, at, tracer);
    singe(&mut hits.boom, at, tracer);
    scorch(hits, at, tracer);
}
