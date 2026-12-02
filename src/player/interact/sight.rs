//! The aim of each frame: one ray from the crosshair, the things it passes through, the one the
//! robot would use, and the outline moved onto it.
//!
//! The ray leaves the camera, in first or third person, and stops at the first solid it meets that
//! is not the robot itself. A thing with a collider of its own is aimed at where the ray hits it;
//! any other is aimed at by its box. Of the things in sight before that first solid, ahead of the
//! robot and within their reach of it, the first along the ray is the one. Nothing is aimed at
//! through a wall, and only one thing is aimed at.

use avian3d::prelude::*;
use bevy::camera::primitives::Aabb;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::aim::{Aimable, Aimed};
use super::pick::{Sighted, Wall, enters, nearest};
use super::tune::{DEPTH, LONGEST};
use crate::player::Player;
use crate::render::{GameCamera, Outlined};

/// A thing that can be aimed at, as the aim reads it.
type Thing<'a> = (Entity, &'a Aimable, &'a GlobalTransform, Option<&'a Aabb>);

/// What the aim reads: the eyes, the robot, the colliders and the things that can be aimed at.
#[derive(SystemParam)]
pub struct Sight<'w, 's> {
    /// The game camera.
    camera: Query<'w, 's, &'static GlobalTransform, With<GameCamera>>,
    /// The body of the robot of this machine.
    robot: Query<'w, 's, (Entity, &'static GlobalTransform), With<Player>>,
    /// The colliders of the world.
    space: SpatialQuery<'w, 's>,
    /// Every thing that can be aimed at.
    things: Query<'w, 's, Thing<'static>>,
    /// The parents, to tell the colliders of the robot from a wall.
    parents: Query<'w, 's, &'static ChildOf>,
    /// The sensors, which the ray passes through.
    sensors: Query<'w, 's, (), With<Sensor>>,
}

impl Sight<'_, '_> {
    /// Returns true when `entity` is the robot `me` or carried by it.
    fn mine(&self, me: Entity, entity: Entity) -> bool {
        let mut at = entity;
        for _ in 0..DEPTH {
            if at == me {
                return true;
            }
            let Ok(of) = self.parents.get(at) else {
                return false;
            };
            at = of.parent();
        }
        at == me
    }

    /// Returns the first solid the ray from `from` along `dir` meets within `length` metres, past
    /// the robot `me` and the sensors.
    fn wall(&self, me: Entity, (from, dir): (Vec3, Dir3), length: f32) -> Option<Wall> {
        let past = |entity: Entity| !self.sensors.contains(entity) && !self.mine(me, entity);
        let filter = SpatialQueryFilter::default();
        let hit = self
            .space
            .cast_ray_predicate(from, dir, length, true, &filter, &past)?;
        Some(Wall {
            entity: hit.entity,
            at: hit.distance,
        })
    }

    /// Returns the thing the robot aims at, gathering the things the ray passes through in `seen`.
    fn pick(&self, seen: &mut Vec<Sighted>) -> Option<Entity> {
        let eye = self.camera.single().ok()?;
        let (me, body) = self.robot.single().ok()?;
        let (from, robot) = (eye.translation(), body.translation());
        let ray = (from, eye.forward().as_vec3());
        let wall = self.wall(me, (from, eye.forward()), from.distance(robot) + LONGEST);
        let solid = wall.and_then(|wall| {
            let (_, thing, ..) = self.things.get(wall.entity).ok()?;
            Some(Sighted {
                entity: wall.entity,
                enter: wall.at,
                reach: thing.reach,
            })
        });
        seen.clear();
        seen.extend(solid);
        seen.extend(self.things.iter().filter_map(|t| boxed(t, ray, robot)));
        nearest(seen.drain(..), ray, robot, wall)
    }
}

/// Returns where the ray `ray` enters the box of `thing`, when it has one and stands near enough
/// to the robot at `robot` to be reached at all.
fn boxed((entity, thing, pose, aabb): Thing, ray: (Vec3, Vec3), robot: Vec3) -> Option<Sighted> {
    let mesh = aabb.map(|aabb| (Vec3::from(aabb.center), Vec3::from(aabb.half_extents)));
    let (centre, half) = thing.bounds.or(mesh)?;
    let size = (half * pose.scale().abs()).length();
    let near = pose.transform_point(centre).distance(robot) <= thing.reach + size;
    let enter = near.then(|| enters(&pose.affine(), (centre, half), ray))??;
    Some(Sighted {
        entity,
        enter,
        reach: thing.reach,
    })
}

/// Names `next` as the thing aimed at and moves the outline from the last one to it.
fn aim(commands: &mut Commands, aimed: &mut Aimed, next: Option<Entity>) {
    if let Some(last) = aimed.entity {
        commands.entity(last).try_remove::<Outlined>();
    }
    if let Some(next) = next {
        commands.entity(next).try_insert(Outlined);
    }
    aimed.entity = next;
}

/// Finds the thing the robot aims at this frame and outlines it. Writes only when it changed.
pub fn target(
    sight: Sight,
    mut aimed: ResMut<Aimed>,
    mut commands: Commands,
    mut seen: Local<Vec<Sighted>>,
) {
    let next = sight.pick(&mut seen);
    if aimed.entity != next {
        aim(&mut commands, &mut aimed, next);
    }
}

/// Aims at nothing, while the robot is not on foot or a screen holds the keys.
pub fn forget(mut commands: Commands, mut aimed: ResMut<Aimed>) {
    aim(&mut commands, &mut aimed, None);
}

/// Run condition: something is aimed at.
pub fn aiming(aimed: Res<Aimed>) -> bool {
    aimed.entity.is_some()
}
