//! The clusters of giant fungi of a cave in the world: each one entity with its mesh, its glow and its
//! collider, named in the quarry ledger like a rock, so a cluster the robot picked stays gone for everyone
//! and in the world file.

use avian3d::prelude::*;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::flora::shroom::Fungus;
use super::plan::CavePlan;
use crate::universe::hash::child;
use crate::world::NOT_ANIMALS;
use crate::world::rocks::{RockId, RockTaken, Taken};

/// Salt of the ids of the clusters of fungi of a cave, apart from those of its mineral nodes.
const FUNGUS_SALT: u64 = 0x0F07_6A15_C1A5_7E25;

/// One cluster of giant fungi of a cave, which the robot picks whole.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct CaveFungus {
    /// Its id in the quarry ledger.
    pub id: RockId,
    /// How many fungi it holds.
    pub caps: u32,
}

/// Returns the id of cluster `idx` of the cave of `plan`.
pub fn id_of(plan: &CavePlan, idx: usize) -> RockId {
    RockId(child(plan.seed ^ FUNGUS_SALT, idx as u64))
}

/// Spawns the clusters `fungi` of the cave of `plan` under `root`, glowing in `glow`, each its own solid,
/// and none that `taken` says was picked. A glowing fungus casts no shadow over the light it gives.
pub fn spawn_cave_fungi(
    commands: &mut Commands,
    (plan, fungi): (&CavePlan, Vec<Fungus>),
    (meshes, glow): (&mut Assets<Mesh>, &Handle<StandardMaterial>),
    (taken, root): (&Taken, Entity),
) {
    for fungus in fungi {
        let id = id_of(plan, fungus.idx);
        if taken.left(id) <= 0.0 {
            continue;
        }
        let drawn = (
            Mesh3d(meshes.add(fungus.mesh)),
            MeshMaterial3d(glow.clone()),
            NotShadowCaster,
        );
        let named = CaveFungus {
            id,
            caps: fungus.caps,
        };
        let place = (Transform::from_translation(fungus.base), ChildOf(root));
        let mut spawned = commands.spawn((drawn, named, place));
        if let Some(collider) = fungus.collider {
            let layers = CollisionLayers::new(NOT_ANIMALS, LayerMask::ALL);
            spawned.insert((RigidBody::Static, collider, layers));
        }
    }
}

/// Despawns each cluster of fungi a [`RockTaken`] names, picked here or by another robot.
pub fn sync_picked_fungi(
    mut commands: Commands,
    mut told: MessageReader<RockTaken>,
    fungi: Query<(Entity, &CaveFungus)>,
) {
    for taken in told.read() {
        let picked = fungi.iter().filter(|(_, fungus)| fungus.id == taken.id);
        for (entity, _) in picked {
            commands.entity(entity).try_despawn();
        }
    }
}
