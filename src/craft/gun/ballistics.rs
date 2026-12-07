//! Ballistic tracer gravity integration, and world, fauna, and PvP hit resolution. A round lands its
//! energy times the share the tissue it struck takes of its load; a piercing round flies on through
//! a small animal, and an explosive round or a shell bursts where it stops ([`super::boom`]). Every
//! round shows its impact on what it struck ([`super::impact`]), the replayed rounds of the other
//! players too, which land no blow here.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::boom::{Boom, boom, mark, spray, struck};
use super::impact::{Struck, ending, flesh, show, solid};
use super::load::Load;
use super::load::tissue::bite;
use super::load::tune::{PIERCE_GAP, PIERCE_KEEP, PIERCE_KG};
use super::range::carried;
use super::robots::pvp_hit;
use super::{BulletTracer, RobotStruck};
use crate::avatar::Own;
use crate::avatar::strike::sense::{Parts, first};
use crate::avatar::strike::{Hit, Land, Meets, Outcome, Solids, Tip};
use crate::craft::build::{Blow, Intent, Mode};
use crate::craft::matter::Mineral;
use crate::fauna::{Beast, Live};
use crate::net::{Remote, Remotes};
use crate::settings::{Persistent, Settings};
use crate::space::{Anchor, up};
use crate::world::{Stone, Timber};

/// World collision, fauna hitboxes, and local player identity read during tracer stepping.
#[derive(SystemParam)]
pub struct TraceWorld<'w, 's> {
    /// Avian spatial query for solid world colliders.
    pub(super) world: SpatialQuery<'w, 's>,
    /// Planet anchor, terrain, and chunk data for drawn ground collision.
    pub(super) land: Land<'w>,
    /// Fauna part bounding boxes.
    pub(super) parts: Parts<'w, 's>,
    /// Living creature marker query.
    pub(super) creatures: Query<'w, 's, (), Live>,
    /// The drawn animals, for the tissue of the part a round strikes.
    pub(super) beasts: Query<'w, 's, &'static Beast>,
    /// Local player and body entity lookup.
    pub(super) own: Own<'w, 's>,
    /// The colliders of trunks and cacti.
    pub(super) timber: Query<'w, 's, (), With<Timber>>,
    /// The colliders of stones and minerals.
    pub(super) stones: Query<'w, 's, (), With<Stone>>,
    /// The settings, for whether blood is shown.
    pub(super) settings: Option<Res<'w, Persistent<Settings>>>,
}

/// Hit outputs and multiplayer state used while stepping tracers.
#[derive(SystemParam)]
pub struct TraceHits<'w, 's> {
    /// Fauna hit message writer.
    pub(super) hits: MessageWriter<'w, Hit>,
    /// Remote players tracked in a networked session.
    pub(super) remotes: Option<Res<'w, Remotes>>,
    /// The blows on the robots of the others, which the session tells them.
    pub(super) robots: MessageWriter<'w, RobotStruck>,
    /// Remote robot puppet transforms.
    pub(super) puppets: Query<'w, 's, &'static GlobalTransform, With<Remote>>,
    /// What a burst, the flecks of a special round and the dust of an explosion write.
    pub(super) boom: Boom<'w, 's>,
}

/// Returns impact energy in joules scaled from chassis `damage` and bullet `ammo` density.
pub fn bullet_energy(damage: f32, ammo: Mineral) -> f32 {
    let density_factor = (ammo.material().density / 2600.0).sqrt().clamp(0.7, 1.5);
    2.2 * damage * density_factor
}

/// Builds a [`Hit`] message for a round of `tracer` striking `victim`'s `part` at `at`, carrying
/// the share `bite` of its energy that the tissue there takes.
fn make_hit(
    attacker: Entity,
    (victim, part, at): (Entity, Entity, Vec3),
    tracer: &BulletTracer,
    bite: f32,
) -> Hit {
    let mat = tracer.ammo.material();
    let blow = Blow {
        energy: bullet_energy(tracer.damage, tracer.ammo) * bite * carried(tracer, at),
        mode: Mode::Stab,
        width: 0.012,
        area: 1.2e-4,
        hardness: mat.hardness,
        dull: false,
    };
    Hit {
        attacker,
        item: u32::MAX,
        victim,
        part,
        at,
        along: tracer.vel.normalize_or(Vec3::NEG_Z),
        blow,
        intent: Intent::Pierce,
        tip: Tip {
            stiffness: mat.stiffness,
            mass: 0.04,
        },
        outcome: Outcome::Clean,
        load: tracer.load,
    }
}

/// Checks segment `seg` against live fauna parts and returns where it struck, the mass of the
/// animal and the animal. A round of this machine lands a [`Hit`] there; a replayed round of another
/// player only stops, as its blow comes through the network.
fn fauna_hit(
    tracer: &BulletTracer,
    seg: [Vec3; 2],
    world: &TraceWorld,
    hits: &mut TraceHits,
) -> Option<(Vec3, f32, Entity)> {
    let (part, victim, at) = first(&world.parts, &world.creatures, (seg, seg), 0.14)?;
    let (kind, mass) = struck(world, (victim, part)).unzip();
    if tracer.local {
        let attacker = world.own.body().map_or(victim, |(_, body)| body);
        let share = kind.map_or(1.0, |kind| bite(tracer.load, kind));
        hits.hits
            .write(make_hit(attacker, (victim, part, at), tracer, share));
    }
    Some((at, mass.unwrap_or(f32::MAX), victim))
}

/// Moves `tracer` one step of `dt` seconds under the fall of its round, and returns the segment
/// it swept.
fn fly(
    tracer: &mut BulletTracer,
    place: &mut Transform,
    anchor: Option<&Anchor>,
    dt: f32,
) -> [Vec3; 2] {
    let up_dir = anchor.map_or(Vec3::Y, |a| up(a, tracer.pos));
    let prev = tracer.pos;
    tracer.vel -= tracer.drop * up_dir * dt;
    let next = prev + tracer.vel * dt;
    (tracer.prev, tracer.pos) = (prev, next);
    tracer.life -= dt;
    tracer.flown += next.distance(prev);
    place.translation = next;
    place.rotation = Quat::from_rotation_arc(Vec3::Z, tracer.vel.normalize_or(Vec3::NEG_Z));
    [prev, next]
}

/// Returns true when a piercing `tracer` that struck an animal of `mass` kilograms at `at` flies
/// on through it, carried past the body and keeping [`PIERCE_KEEP`] of its damage. It goes through
/// one body: it flies on as a plain round.
fn pierce(tracer: &mut BulletTracer, (at, mass): (Vec3, f32)) -> bool {
    if tracer.load != Load::Piercing || mass >= PIERCE_KG {
        return false;
    }
    let on = at + tracer.vel.normalize_or(Vec3::NEG_Z) * PIERCE_GAP;
    tracer.flown -= tracer.pos.distance(at) - PIERCE_GAP;
    tracer.pos = on;
    tracer.damage *= PIERCE_KEEP;
    tracer.load = Load::Plain;
    true
}

/// Bursts the round of `tracer` of `entity` at `end` when it carries a blast: a round of this
/// machine strikes all near, a replayed round of another player only marks its burst.
fn burst_at(
    world: &TraceWorld,
    hits: &mut TraceHits,
    (entity, tracer): (Entity, &BulletTracer),
    end: Vec3,
) {
    if tracer.blast <= 0.0 {
        return;
    }
    let by = world.own.body().map_or(entity, |(_, body)| body);
    match tracer.local {
        true => boom(world, hits, (end, by), (tracer.blast, tracer.load)),
        false => mark(world, &mut hits.boom, end, tracer.blast),
    }
    spray(&mut hits.boom, end, tracer);
}

/// Steps the round of `tracer` of `entity` one frame of `dt` seconds: it flies, shows the impact of
/// what it struck, lands its blows when this machine fired it, and bursts where it stops. Returns
/// true when it stops.
fn step_one(
    world: &TraceWorld,
    hits: &mut TraceHits,
    (entity, tracer, place): (Entity, &mut BulletTracer, &mut Transform),
    dt: f32,
) -> bool {
    let anchor = world.land.0.as_deref();
    let [prev, next] = fly(tracer, place, anchor, dt);
    let own = tracer.shooter.unwrap_or(Entity::PLACEHOLDER);
    let touch = Solids::new(&world.world, &world.land, own).meet(prev, next);
    let seg = [prev, touch.map_or(next, |touch| touch.at)];
    let animal = fauna_hit(tracer, seg, world, hits);
    let robot = tracer
        .local
        .then(|| pvp_hit(tracer, seg, anchor.is_some(), hits))
        .flatten();
    let body = animal.map(|(at, _, victim)| (at, flesh(world, victim)));
    let met = touch.map(|t| solid(world, (prev, t.at, t.normal), own));
    if let Some(impact) = ending(tracer, body.or(robot.map(|at| (at, Struck::Metal))), met) {
        show(&mut hits.boom, &impact, tracer);
    }
    let through = animal.is_some_and(|(at, mass, _)| pierce(tracer, (at, mass)));
    let stops = ((animal.is_some() || robot.is_some()) && !through)
        || touch.is_some()
        || tracer.life <= 0.0;
    if stops {
        burst_at(
            world,
            hits,
            (entity, &*tracer),
            animal.map_or(seg[1], |(at, ..)| at),
        );
    }
    stops
}

/// Integrates gravity on flying tracers and resolves solid, fauna, and remote PvP impacts, and lets
/// go of the rounds that stopped.
pub fn step_tracers(
    mut commands: Commands,
    time: Res<Time>,
    world: TraceWorld,
    mut hits: TraceHits,
    mut tracers: Query<(Entity, &mut BulletTracer, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut tracer, mut place) in &mut tracers {
        if step_one(&world, &mut hits, (entity, &mut *tracer, &mut *place), dt) {
            commands.entity(entity).despawn();
        }
    }
}
