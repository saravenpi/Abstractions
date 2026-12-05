//! Aiming at a rock, a mineral node of a cave, a tree, or ground under the crosshair within interact
//! reach: the terrain, dug ground, or the rock of a cave, which answers a blow with why it stays whole.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::debris::Chunk;
use crate::craft::pack::tune::{REACH, SIGHT};
use crate::player::Player;
use crate::render::GameCamera;
use crate::sim::PlayerId;
use crate::world::Chunks;
use crate::world::caves::{CaveMineralNode, CaveRock};
use crate::world::rocks::Rock;
use crate::world::trees::Tree;
use crate::world::vox::Dug;

/// What the aim reads: the camera, the local robot, the physics world, the loaded chunks, the
/// What a ray of the aim looks through: the robot and the chunks drawn under dug ground.
type Hidden = Or<(With<Player>, With<Chunk>)>;

/// The players and their ids, to tell the local robot.
type Players = (&'static GlobalTransform, &'static PlayerId);

/// mineral nodes of the caves, the bricks of dug ground and the rock of the caves. The robot and the
/// debris of a break are looked through.
#[derive(SystemParam)]
pub struct Aim<'w, 's> {
    camera: Query<'w, 's, &'static GlobalTransform, With<GameCamera>>,
    players: Query<'w, 's, Players, With<Player>>,
    space: SpatialQuery<'w, 's>,
    hidden: Query<'w, 's, (), Hidden>,
    placed: Query<'w, 's, &'static GlobalTransform>,
    chunks: Res<'w, Chunks>,
    nodes: Query<'w, 's, &'static CaveMineralNode>,
    dug: Query<'w, 's, (), With<Dug>>,
    rock: Query<'w, 's, (), With<CaveRock>>,
}

impl Aim<'_, '_> {
    /// Casts a reach-bounded ray along the camera forward axis, returning the entity hit, the world
    /// point and the unit normal of the surface there.
    fn cast(&self) -> Option<(Entity, Vec3, Vec3)> {
        let eye = self.camera.single().ok()?;
        let body = self
            .players
            .iter()
            .find(|(_, id)| **id == PlayerId::LOCAL)?;
        let dir = eye.forward();
        let filter = SpatialQueryFilter::default();
        let seen = |entity: Entity| !self.hidden.contains(entity);
        let hit =
            self.space
                .cast_ray_predicate(eye.translation(), dir, SIGHT, true, &filter, &seen)?;
        let point = eye.translation() + *dir * hit.distance;
        let near = point.distance(body.0.translation()) <= REACH;
        near.then_some((hit.entity, point, hit.normal))
    }

    /// Casts the same ray, returning the entity hit and the world point.
    fn ray(&self) -> Option<(Entity, Vec3)> {
        self.cast().map(|(entity, point, _)| (entity, point))
    }

    /// Returns true when `entity` is ground a blow may strike: loaded terrain, dug ground, or the
    /// rock of a cave, which the dig then refuses with its reason.
    fn is_ground(&self, entity: Entity) -> bool {
        self.chunks.is_terrain(entity) || self.dug.contains(entity) || self.rock.contains(entity)
    }

    /// Returns the world point and the unit normal of the face of loaded terrain, dug ground or
    /// cave rock under the crosshair when within [`REACH`].
    pub fn face(&self) -> Option<(Vec3, Vec3)> {
        let (entity, point, normal) = self.cast()?;
        self.is_ground(entity).then_some((point, normal))
    }

    /// Returns the rock under the crosshair when within [`REACH`] of the local robot: a rock prop of
    /// a chunk, or a mineral node of a cave, which is broken up the same way.
    pub fn rock(&self) -> Option<(Rock, Vec3)> {
        let (entity, point) = self.ray()?;
        if let Ok(node) = self.nodes.get(entity) {
            return Some((node.rock, point));
        }
        let props = self.placed.get(entity).ok()?;
        let local = props.affine().inverse().transform_point3(point);
        self.chunks
            .rock_under(entity, local)
            .map(|rock| (rock, point))
    }

    /// Returns the standing tree under the crosshair when within [`REACH`] of the local robot.
    pub fn tree(&self) -> Option<(Tree, Vec3)> {
        let (entity, point) = self.ray()?;
        let props = self.placed.get(entity).ok()?;
        let local = props.affine().inverse().transform_point3(point);
        self.chunks
            .tree_under(entity, local)
            .map(|tree| (tree, point))
    }

    /// Returns the world point on loaded terrain, on dug ground or on cave rock under the crosshair
    /// when within [`REACH`].
    pub fn ground(&self) -> Option<Vec3> {
        let (entity, point) = self.ray()?;
        self.is_ground(entity).then_some(point)
    }
}
