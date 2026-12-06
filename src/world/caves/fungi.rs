//! The flora of a cave put in the world: its crystals, its hanging roots, and its clusters of giant
//! fungi, each one entity with its mesh, its glow and its collider, named in the quarry ledger like a
//! rock, so a cluster the robot picked stays gone for everyone and in the world file.

use avian3d::prelude::*;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::flesh::{FleshMaterial, flesh};
use super::flora::shroom::Fungus;
use super::plan::CavePlan;
use super::props::glow_material;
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

/// Spawns the clusters `fungi` of the cave of `plan` under `root`, drawn in `flesh` once it is made, each
/// its own solid, and none that `taken` says was picked. A glowing fungus casts no shadow over the light
/// it gives.
fn spawn_cave_fungi(
    commands: &mut Commands,
    (plan, fungi): (&CavePlan, Vec<Fungus>),
    (meshes, flesh): (&mut Assets<Mesh>, Option<&Handle<FleshMaterial>>),
    (taken, root): (&Taken, Entity),
) {
    for fungus in fungi {
        let id = id_of(plan, fungus.idx);
        if taken.left(id) <= 0.0 {
            continue;
        }
        let drawn = (Mesh3d(meshes.add(fungus.mesh)), NotShadowCaster);
        let named = CaveFungus {
            id,
            caps: fungus.caps,
        };
        let place = (Transform::from_translation(fungus.base), ChildOf(root));
        let mut spawned = commands.spawn((drawn, named, place));
        if let Some(flesh) = flesh {
            spawned.insert(MeshMaterial3d(flesh.clone()));
        }
        if let Some(collider) = fungus.collider {
            let layers = CollisionLayers::new(NOT_ANIMALS, LayerMask::ALL);
            spawned.insert((RigidBody::Static, collider, layers));
        }
    }
}

/// Spawns the flora of a cave under `root` from `stores`: its hanging roots `hanging` and its clusters
/// of fungi `fungi` in the flesh material where the renderer runs, its crystals `crystals` in the glow
/// material, all glowing `glow`, and no fungus that `taken` says was picked. An empty mesh is not spawned.
pub fn spawn_flora(
    commands: &mut Commands,
    (meshes, materials, store): (
        &mut Assets<Mesh>,
        &mut Assets<StandardMaterial>,
        Option<&mut Assets<FleshMaterial>>,
    ),
    (hanging, crystals, glow): (Mesh, Mesh, LinearRgba),
    grown: (&CavePlan, Vec<Fungus>),
    (taken, root): (&Taken, Entity),
) {
    let living = store.map(|store| store.add(flesh(glow)));
    let at = (Transform::default(), ChildOf(root), NotShadowCaster);
    if crystals.count_vertices() > 0 {
        let lit = MeshMaterial3d(materials.add(glow_material(glow)));
        commands.spawn((Mesh3d(meshes.add(crystals)), lit, at.clone()));
    }
    if hanging.count_vertices() > 0 {
        let mut roots = commands.spawn((Mesh3d(meshes.add(hanging)), at));
        if let Some(living) = &living {
            roots.insert(MeshMaterial3d(living.clone()));
        }
    }
    spawn_cave_fungi(commands, grown, (meshes, living.as_ref()), (taken, root));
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
