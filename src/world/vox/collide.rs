//! The entities of the bricks: one per brick with a surface, a child of the chunk of its region, with
//! its mesh and its trimesh collider in the frame of that chunk, and its crystals as its children.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::crystal::Crystal;
use super::embed::Shape;
use super::lit::{Lit, Shown};
use super::sprout::Grower;
use crate::world::props::PropAssets;
use crate::world::{Chunks, GROUND};

/// Marks the entity of a brick: dug ground, which the pick digs as it digs the height field.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Dug;

/// What drawing a brick needs: commands, the meshes and the ground material.
#[derive(SystemParam)]
pub struct Kit<'w, 's> {
    /// Spawns and changes the brick entities.
    commands: Commands<'w, 's>,
    /// Holds the brick meshes.
    meshes: ResMut<'w, Assets<Mesh>>,
    /// The ground material.
    assets: Res<'w, PropAssets>,
    /// Grows the crystals of a brick.
    grower: Grower<'w>,
}

/// Returns how a brick hangs from a chunk that draws its finest mesh when `near`: drawn, else hidden
/// under the uncut coarser mesh.
fn seen(near: bool) -> Visibility {
    if near {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Spawns the entity of a brick drawn with `drawn` as a child of chunk `host`, and returns it.
fn spawn(kit: &mut Kit, (host, near): (Entity, bool), drawn: &(Handle<Mesh>, Collider)) -> Entity {
    let material = MeshMaterial3d(kit.assets.material.clone());
    let layers = CollisionLayers::new(GROUND, LayerMask::ALL);
    let body = (drawn.1.clone(), layers, Dug, ChildOf(host));
    let look = (
        Mesh3d(drawn.0.clone()),
        material,
        Transform::default(),
        seen(near),
    );
    kit.commands.spawn((look, body)).id()
}

impl Kit<'_, '_> {
    /// Draws brick `brick` of `shown` with `shape`, or takes it away when it has no surface. Its
    /// crystals are those of the new surface: the ones of the surface before go.
    pub fn install(&mut self, shown: &mut Shown, (brick, shape): (IVec3, Option<Shape>)) {
        for sprout in shown.sprouts.remove(&brick).unwrap_or_default() {
            self.commands.entity(sprout).try_despawn();
        }
        let Some(shape) = shape else {
            shown.drawn.remove(&brick);
            shown.crystals.remove(&brick);
            if let Some(entity) = shown.entities.remove(&brick) {
                self.commands.entity(entity).try_despawn();
            }
            return;
        };
        let drawn = (self.meshes.add(shape.mesh), shape.collider);
        if let Some(entity) = shown.entities.get(&brick).copied() {
            let look = (Mesh3d(drawn.0.clone()), drawn.1.clone());
            self.commands.entity(entity).try_insert(look);
        } else if let Some(host) = shown.host {
            let entity = spawn(self, (host, shown.near), &drawn);
            shown.entities.insert(brick, entity);
        }
        shown.drawn.insert(brick, drawn);
        self.sprout(shown, brick, &shape.crystals);
        shown.crystals.insert(brick, shape.crystals);
    }

    /// Grows `crystals` on the entity of brick `brick` of `shown`, when it has one.
    fn sprout(&mut self, shown: &mut Shown, brick: IVec3, crystals: &[Crystal]) {
        let Some(entity) = shown.entities.get(&brick).copied() else {
            return;
        };
        let grown = self
            .grower
            .grow((&mut self.commands, &mut *self.meshes), entity, crystals);
        shown.sprouts.insert(brick, grown);
    }

    /// Hangs every drawn brick of `shown` from chunk `host` again, which drew its finest mesh when `near`,
    /// with its crystals.
    fn rehost(&mut self, shown: &mut Shown, (host, near): (Entity, bool)) {
        for entity in shown.entities.values() {
            self.commands.entity(*entity).try_despawn();
        }
        shown.host = Some(host);
        shown.near = near;
        let spawned: Vec<_> = shown
            .drawn
            .iter()
            .map(|(brick, drawn)| (*brick, spawn(self, (host, near), drawn)))
            .collect();
        shown.entities = spawned.into_iter().collect();
        shown.sprouts.clear();
        for (brick, crystals) in std::mem::take(&mut shown.crystals) {
            self.sprout(shown, brick, &crystals);
            shown.crystals.insert(brick, crystals);
        }
    }
}

/// Keeps the bricks of every living region on the chunk entity of its leaf, and drawn only while that
/// chunk draws its finest mesh.
pub fn host(mut lit: ResMut<Lit>, chunks: Res<Chunks>, mut kit: Kit) {
    let level = lit.scale.0;
    for (key, shown) in lit.shown.iter_mut() {
        let Some((entity, near)) = chunks.leaf(key.id(level)) else {
            continue;
        };
        if shown.host != Some(entity) {
            kit.rehost(shown, (entity, near));
        } else if shown.near != near {
            shown.near = near;
            for brick in shown.entities.values() {
                kit.commands.entity(*brick).try_insert(seen(near));
            }
        }
    }
}
