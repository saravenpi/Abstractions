//! Growing the crystals of a brick in the world: each a child of the entity of its brick, so it hides
//! and goes with it, drawn with the shared shape and the material of a mineral node of a cave, solid with
//! the hull of that shape, and mined as one. A crystal the quarry ledger says is used up is not grown,
//! and one partly quarried grows smaller.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::crystal::{Crystal, standing};
use crate::world::NOT_ANIMALS;
use crate::world::caves::node::{node_hull, variant, whole};
use crate::world::caves::props::{node_material, node_shape};
use crate::world::caves::{ActiveCaves, CaveMineralNode};
use crate::world::ground::NodeMaterial;
use crate::world::rocks::Taken;

/// What growing a crystal reads: the quarry ledger and the materials of the mineral nodes. Without the
/// ledger or the caves, as in a world that draws neither, no crystal grows.
#[derive(SystemParam)]
pub struct Grower<'w> {
    /// What was quarried from each rock.
    taken: Option<Res<'w, Taken>>,
    /// The caves, which hold the materials of the mineral nodes.
    caves: Option<ResMut<'w, ActiveCaves>>,
    /// The materials of the mineral nodes.
    materials: Option<ResMut<'w, Assets<NodeMaterial>>>,
}

impl Grower<'_> {
    /// Spawns those of `crystals` that still stand as children of brick entity `brick`, and returns
    /// their entities.
    pub fn grow(
        &mut self,
        (commands, meshes): (&mut Commands, &mut Assets<Mesh>),
        brick: Entity,
        crystals: &[Crystal],
    ) -> Vec<Entity> {
        let taken = self.taken.as_deref().filter(|_| !crystals.is_empty());
        let stores = (self.caves.as_mut(), self.materials.as_mut());
        let (Some(taken), (Some(caves), Some(materials))) = (taken, stores) else {
            return Vec::new();
        };
        let mut grown = Vec::new();
        for (crystal, left) in standing(crystals, taken) {
            let rock = crystal.rock(left);
            let place = Transform::from_translation(crystal.at)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, crystal.out))
                .with_scale(Vec3::splat(rock.scale));
            let form = (crystal.mineral, variant(crystal.id.0), whole(left));
            let look = (
                Mesh3d(node_shape(caves, meshes, form)),
                MeshMaterial3d(node_material(caves, materials, crystal.mineral)),
                place,
            );
            let node = CaveMineralNode {
                rock,
                base_scale: crystal.scale,
            };
            let hull = node_hull(form.0, form.1, form.2);
            let body = (hull, CollisionLayers::new(NOT_ANIMALS, LayerMask::ALL));
            grown.push(commands.spawn((look, body, node, ChildOf(brick))).id());
        }
        grown
    }
}
