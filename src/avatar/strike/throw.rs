//! Flying: a thrown javelin through the world under the gravity and the air of the planet, and its
//! arrival in an animal or the ground, the animal first when its point passed it before the ground.
//! It is let go by [`super::loose`] and taken again by [`super::pull`].

use avian3d::collider_tree::ColliderTrees;
use avian3d::prelude::*;
use bevy::prelude::*;

use super::flight::{Rest, Spear, fly, pierces, vane};
use super::hit::Hit;
use super::javelin::tune::LIE;
use super::javelin::{Ground, Meet, Planet, Quiver, lie, meet, planted};
use super::landing::{arrival, grounded, spent, steady};
use super::outcome::Outcome;
use super::sense::{Parts, first};
use super::solid::{Land, Meets, Solids, Touch};
use super::tune::REST_SPEED;
use crate::audio::Impact;
use crate::fauna::Live;
use crate::space::{Rebased, local_gravity};
use crate::world::SolidGround;

/// Lands `spear`, the entity `entity` placed at `place`, on what it met at `touch`: it plants
/// there and quivers, or glances off and, once slow on the ground, lies on it. It sounds a thud on
/// soft ground and a clack where it glances.
fn arrive(
    commands: &mut Commands,
    (entity, spear, place): (Entity, &mut Spear, &mut Transform),
    ground: &impl Ground,
    touch: Touch,
) -> Impact {
    let Touch {
        at: point,
        normal,
        soil,
        ..
    } = touch;
    let axis = place.rotation * Vec3::Y;
    let mut impact = grounded(spear, point, soil);
    match meet(spear, axis, (normal, soil)) {
        Meet::Plant(deep) => {
            *place = planted(point, axis, deep);
            commands
                .entity(entity)
                .insert(Quiver::of(place.rotation, axis, spear.velocity));
            (spear.rest, spear.velocity) = (Rest::Stuck, Vec3::ZERO);
        }
        Meet::Glance(velocity) => {
            impact.deflected = true;
            place.translation = point + normal * LIE;
            spear.velocity = velocity;
            if velocity.length() < REST_SPEED && ground.clearance(point).abs() < 0.5 {
                let length = spear.item.build.grip + spear.item.build.reach();
                *place = lie(ground, point, axis, length);
                (spear.rest, spear.velocity) = (Rest::Lying, Vec3::ZERO);
            }
        }
    }
    impact
}

/// What one frame of flight of a javelin comes to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Flown {
    /// It flies on to this point at this velocity.
    Air(Vec3, Vec3),
    /// It meets the part of an animal: the part, the animal and the point.
    Animal(Entity, Entity, Vec3),
    /// It meets a collider or the ground there.
    Ground(Touch),
}

/// Returns what the frame of `dt` seconds of a javelin whose point is at `from` at `velocity` comes
/// to, under `gravity` and a drag of `drag` per metre: the step is cut where it meets `solids`, then
/// the path from `start`, where its point was when last swept, to that end is swept by `animals`,
/// so an animal the point passed before the ground or before its first frame takes the blow.
pub fn flown(
    [start, from, velocity]: [Vec3; 3],
    (gravity, drag, dt): (Vec3, f32, f32),
    solids: &impl Meets,
    animals: impl Fn(Vec3, Vec3) -> Option<(Entity, Entity, Vec3)>,
) -> Flown {
    let (to, next) = fly(from, velocity, gravity, drag, dt);
    let touch = solids.meet(from, to);
    let end = touch.map_or(to, |touch| touch.at);
    match (animals(start, end), touch) {
        (Some((part, victim, at)), _) => Flown::Animal(part, victim, at),
        (None, Some(touch)) => Flown::Ground(touch),
        (None, None) => Flown::Air(to, next),
    }
}

/// Lands `spear`, the entity `entity` placed at `place`, on `part` of `victim` at `at`: it stays
/// in the animal when the blow gets through, else it bounces back off it.
fn struck(
    (commands, hits): (&mut Commands, &mut MessageWriter<Hit>),
    (entity, spear, place): (Entity, &mut Spear, &mut Transform),
    (part, victim, at): (Entity, Entity, Vec3),
    root: Option<&GlobalTransform>,
) {
    let mut hit = arrival(spear, (victim, part, at));
    let stuck = pierces(&hit.blow);
    if !stuck {
        hit.outcome = Outcome::Deflected;
    }
    hits.write(hit);
    spent(spear);
    match (stuck, root) {
        (true, Some(root)) => {
            spear.rest = Rest::Stuck;
            place.translation = at;
            let held = GlobalTransform::from(*place).reparented_to(root);
            commands
                .entity(entity)
                .remove::<Rebased>()
                .insert((held, ChildOf(victim)));
        }
        _ => spear.velocity = -spear.velocity * super::tune::RESTITUTION,
    }
}

/// Run condition: some javelin is out and the colliders it may meet are built.
pub fn flying(spears: Query<(), With<Spear>>, trees: Option<Res<ColliderTrees>>) -> bool {
    !spears.is_empty() && trees.is_some()
}

/// Returns the frame of `spear` whose point is at `from`: the start of its path to sweep, where it
/// was last swept unless the world was rebased in between, its point and its velocity, then the
/// `gravity`, its drag and the `dt` seconds of the step.
fn leg(spear: &Spear, from: Vec3, (gravity, dt): (Vec3, f32)) -> ([Vec3; 3], (Vec3, f32, f32)) {
    let start = if steady(spear, from) { spear.was } else { from };
    (
        [start, from, spear.velocity],
        (gravity, spear.item.throw.drag, dt),
    )
}

/// What the flight of the javelins reads beside the world: the animals and the blows they take.
type Prey<'w, 's> = (
    Parts<'w, 's>,
    Query<'w, 's, (), Live>,
    Query<'w, 's, &'static GlobalTransform, Live>,
    MessageWriter<'w, Hit>,
);

/// Flies every javelin in the air one frame, once the transforms are placed, under the gravity of
/// the planet and the drag of its air, its shaft turning nose first along its path. The animal its
/// point passed first takes the blow; else it lands on the first collider or drawn ground its step
/// meets: no frame ever leaves its tip under the ground.
pub fn soar(
    (mut commands, time, land): (Commands, Res<Time>, Land),
    (world, mut sounds): (SpatialQuery, MessageWriter<Impact>),
    (parts, creatures, roots, mut hits): Prey,
    mut spears: Query<(Entity, &mut Spear, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let (Some(anchor), Some(solid)) = (land.0.as_deref(), land.1.as_ref().map(SolidGround::solid))
    else {
        return;
    };
    let (ground, globe) = (
        Planet::new(anchor, solid, land.2.as_deref()),
        solid.terrain().globe(),
    );
    for (entity, mut spear, mut place) in
        spears.iter_mut().filter(|(_, s, _)| s.rest == Rest::Flying)
    {
        let from = place.translation;
        let pad = spear.item.build.head.width() / 2.0;
        let prey = |a: Vec3, b: Vec3| first(&parts, &creatures, ([a; 2], [b; 2]), pad);
        let (path, air) = leg(&spear, from, (local_gravity(anchor, globe, from), dt));
        let solids = Solids::new(&world, &land, spear.thrower);
        let into = (entity, &mut *spear, &mut *place);
        match flown(path, air, &solids, prey) {
            Flown::Animal(part, victim, at) => {
                let root = roots.get(victim).ok();
                struck((&mut commands, &mut hits), into, (part, victim, at), root);
            }
            Flown::Ground(touch) => {
                sounds.write(arrive(&mut commands, into, &ground, touch));
            }
            Flown::Air(to, velocity) => fly_on(into.1, into.2, (to, velocity), dt),
        }
        spear.was = place.translation;
    }
}

/// Moves `spear`, placed at `place`, on to `to` at `velocity` after a step of `dt` seconds, its
/// shaft turned by the air.
fn fly_on(spear: &mut Spear, place: &mut Transform, (to, velocity): (Vec3, Vec3), dt: f32) {
    let (stable, axis) = (spear.item.throw.stable, place.rotation * Vec3::Y);
    place.translation = to;
    place.rotation = Quat::from_rotation_arc(Vec3::Y, vane(axis, velocity, stable, dt));
    spear.velocity = velocity;
}
