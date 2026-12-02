//! Ballistic tracer gravity integration, and world, fauna, and PvP hit resolution. A round lands its
//! energy times the share the tissue it struck takes of its load; a piercing round flies on through
//! a small animal, and an explosive round or a shell bursts where it stops ([`super::boom`]).

use abstractions_net::wire::Blow as Told;
use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::BulletTracer;
use super::boom::{Boom, boom, mark, spray, struck};
use super::load::Load;
use super::load::tissue::bite;
use super::load::tune::{PIERCE_GAP, PIERCE_KEEP, PIERCE_KG};
use crate::avatar::Own;
use crate::avatar::strike::sense::{Parts, first};
use crate::avatar::strike::{Hit, Land, Meets, Outcome, Solids, Tip};
use crate::combat;
use crate::craft::build::{Blow, Intent, Mode};
use crate::craft::matter::{Mineral, bullet_mass};
use crate::fauna::{Beast, Live};
use crate::net::{Link, Remote, Remotes, hooks};
use crate::space::{Anchor, up};

/// Radius around a remote robot centre matched by bullet segments, in metres.
const PUPPET_RADIUS: f32 = 0.7;

/// World collision, fauna hitboxes, and local player identity read during tracer stepping.
#[derive(SystemParam)]
pub struct TraceWorld<'w, 's> {
    /// Avian spatial query for solid world colliders.
    world: SpatialQuery<'w, 's>,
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
}

/// Hit outputs and multiplayer state used while stepping tracers.
#[derive(SystemParam)]
pub struct TraceHits<'w, 's> {
    /// Fauna hit message writer.
    pub(super) hits: MessageWriter<'w, Hit>,
    /// Remote players tracked in a networked session.
    pub(super) remotes: Option<Res<'w, Remotes>>,
    /// Network link used to send PvP hits.
    pub(super) link: Option<ResMut<'w, Link>>,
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

/// Returns the closest point along segment `seg` within [`PUPPET_RADIUS`] of `centre`.
fn puppet_reach(seg: [Vec3; 2], centre: Vec3) -> Option<Vec3> {
    let span = seg[1] - seg[0];
    let share = (centre - seg[0]).dot(span) / span.length_squared().max(f32::EPSILON);
    let nearest = seg[0] + span * share.clamp(0.0, 1.0);
    (nearest.distance(centre) < PUPPET_RADIUS).then_some(nearest)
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
        energy: bullet_energy(tracer.damage, tracer.ammo) * bite,
        mode: Mode::Stab,
        width: 0.012,
        area: 1.2e-4,
        hardness: mat.hardness,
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

/// Checks segment `seg` against live fauna parts and emits a [`Hit`] when struck, returning where
/// it struck and the mass of the animal.
fn fauna_hit(
    tracer: &BulletTracer,
    seg: [Vec3; 2],
    world: &TraceWorld,
    hits: &mut TraceHits,
) -> Option<(Vec3, f32)> {
    let (part, victim, at) = first(&world.parts, &world.creatures, (seg, seg), 0.14)?;
    let attacker = world.own.body().map_or(victim, |(_, body)| body);
    let (kind, mass) = struck(world, (victim, part)).unzip();
    let share = kind.map_or(1.0, |kind| bite(tracer.load, kind));
    hits.hits
        .write(make_hit(attacker, (victim, part, at), tracer, share));
    spray(&mut hits.boom, at, tracer);
    Some((at, mass.unwrap_or(f32::MAX)))
}

/// Checks segment `seg` against remote player puppets and sends a network blow if struck.
fn pvp_hit(
    tracer: &BulletTracer,
    seg: [Vec3; 2],
    anchor: Option<&Anchor>,
    hits: &mut TraceHits,
) -> bool {
    let (Some(anchor), Some(remotes), Some(link)) =
        (anchor, hits.remotes.as_deref(), hits.link.as_deref_mut())
    else {
        return false;
    };
    let Some(told) = remotes.robots.iter().find_map(|(victim, track)| {
        let body = hits.puppets.get(track.puppet?).ok()?;
        let at = puppet_reach(seg, body.translation())?;
        let normal = up(anchor, body.translation())
            .as_dvec3()
            .normalize_or(DVec3::Y);
        let turn = DQuat::from_rotation_arc(DVec3::Y, normal)
            .as_quat()
            .inverse();
        let dir = tracer.vel.normalize_or(Vec3::NEG_Z);
        Some(Told {
            victim: *victim,
            at: (turn * (at - body.translation())).to_array(),
            joules: bullet_energy(tracer.damage, tracer.ammo),
            cut: true,
            dir: (turn * dir).to_array(),
            momentum: bullet_mass(tracer.ammo) * tracer.vel.length(),
            kind: combat::Blow::Shot.code(),
        })
    }) else {
        return false;
    };
    hooks::send_blow(link, told);
    true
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
    tracer.pos = at + tracer.vel.normalize_or(Vec3::NEG_Z) * PIERCE_GAP;
    tracer.damage *= PIERCE_KEEP;
    tracer.load = Load::Plain;
    true
}

/// Integrates gravity on flying tracers and resolves solid, fauna, and remote PvP impacts. The
/// round of another player only flies and marks its burst: its blows come through the network.
pub fn step_tracers(
    mut commands: Commands,
    time: Res<Time>,
    world: TraceWorld,
    mut hits: TraceHits,
    mut tracers: Query<(Entity, &mut BulletTracer, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let anchor = world.land.0.as_deref();
    for (entity, mut tracer, mut place) in &mut tracers {
        let [prev, next] = fly(&mut tracer, &mut place, anchor, dt);
        let own = tracer.shooter.unwrap_or(Entity::PLACEHOLDER);
        let solid = Solids::new(&world.world, &world.land, own).meet(prev, next);
        let seg = [prev, solid.map_or(next, |touch| touch.at)];
        let animal = tracer
            .local
            .then(|| fauna_hit(&tracer, seg, &world, &mut hits))
            .flatten();
        let through = animal.is_some_and(|struck| pierce(&mut tracer, struck));
        let hit = animal.is_some() || (tracer.local && pvp_hit(&tracer, seg, anchor, &mut hits));
        let stops = (hit && !through) || solid.is_some() || tracer.life <= 0.0;
        if stops && tracer.blast > 0.0 {
            let end = animal.map_or(seg[1], |(at, _)| at);
            let by = world.own.body().map_or(entity, |(_, body)| body);
            match tracer.local {
                true => boom(&world, &mut hits, (end, by), &tracer),
                false => mark(&world, &mut hits.boom, end, &tracer),
            }
        }
        if stops {
            commands.entity(entity).despawn();
        }
    }
}
