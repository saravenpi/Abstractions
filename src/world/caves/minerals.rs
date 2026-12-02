//! Mineable underground cave mineral crystal and ore boulder nodes sampled from deep planet veins:
//! built in the task that builds the cave, spawned once the quarry ledger says what is left.

use std::f32::consts::TAU;

use avian3d::prelude::*;
use bevy::prelude::*;

use super::plan::CavePlan;
use super::props::build_node_mesh;
use crate::universe::hash::{Rng, child};
use crate::world::mesh::Frame;
use crate::world::rocks::{Mineral, Rock, RockId, RockTaken, Taken, mined_vein};
use crate::world::{Globe, NOT_ANIMALS};

/// Salt for deterministic cave mineral [`RockId`] values.
const NODE_SALT: u64 = 0x04E5_CA7E_9911_3301;

/// One quarryable underground mineral boulder or crystal node inside a cave.
#[derive(Component, Debug, Clone, Copy)]
pub struct CaveMineralNode {
    /// Quarryable rock record compatible with [`Taken`] and [`RockTaken`].
    pub rock: Rock,
    /// Deep underground mineral yielded by this node.
    pub mineral: Mineral,
    /// Original full scale before quarrying shrinkage.
    pub base_scale: f32,
}

/// Computes 4 to 8 deterministic `(local_pos, depth)` sites inside the main chamber and alcoves.
fn node_spots(plan: &CavePlan) -> Vec<(Vec3, f32)> {
    let mut rng = Rng::new(child(plan.seed, 0x70DE));
    let count = 4 + rng.below(5) as usize;
    let mut spots = Vec::with_capacity(count);
    for k in 0..count {
        if k < plan.alcoves.len()
            && let Some(tip) = plan.alcoves[k].spine.last()
        {
            spots.push((
                Vec3::new(tip.pos.x, tip.pos.y - tip.ry * 0.40, tip.pos.z),
                6.5 + rng.unit() as f32 * 2.5,
            ));
        } else {
            let a = TAU * k as f32 / count as f32 + rng.unit() as f32 * 0.4;
            let dist = plan.chamber_radius * (0.58 + rng.unit() as f32 * 0.28);
            let p = Vec3::new(
                plan.chamber_center.x + a.cos() * dist,
                plan.chamber_floor_y,
                plan.chamber_center.z + a.sin() * dist,
            );
            spots.push((p, 4.0 + rng.unit() as f32 * 4.8));
        }
    }
    spots
}

/// A mineral node of a cave, built off the main thread, waiting for the quarry ledger to say how much
/// of it is left.
pub struct NodeBuilt {
    /// Stable identifier in the quarry ledger.
    id: RockId,
    /// Position in the cave frame.
    local: Vec3,
    /// Deep mineral it yields.
    mineral: Mineral,
    /// Full scale before quarrying.
    base_scale: f32,
    /// Its crystal cluster.
    mesh: Mesh,
}

/// Builds the 4 to 8 deep mineral nodes of `plan`, whose cave lies in `frame` on `globe`: their
/// minerals from the veins at their depth, and their meshes. Pure: it runs in the building task.
pub fn build_nodes(plan: &CavePlan, (globe, frame): (&Globe, &Frame)) -> Vec<NodeBuilt> {
    let spots = node_spots(plan).into_iter().enumerate();
    spots
        .map(|(idx, (local, depth))| {
            let id = RockId(child(plan.seed ^ NODE_SALT, idx as u64));
            let world = frame.origin + frame.rot * local.as_dvec3();
            let mineral =
                mined_vein(globe.record(), globe.seed(), world, depth).unwrap_or(Mineral::Quartz);
            NodeBuilt {
                id,
                local,
                mineral,
                base_scale: 0.85 + Rng::new(id.0).unit() as f32 * 0.55,
                mesh: build_node_mesh(mineral, id.0),
            }
        })
        .collect()
}

/// Spawns the mineral `nodes` of a cave as children of `root`, each shrunk to what `taken` says is
/// left of it, and none that was quarried away.
pub fn spawn_cave_minerals(
    commands: &mut Commands,
    nodes: Vec<NodeBuilt>,
    (meshes, material): (&mut Assets<Mesh>, &Handle<StandardMaterial>),
    (taken, root): (&Taken, Entity),
) {
    for node in nodes {
        let left = taken.left(node.id);
        if left <= 0.0 {
            continue;
        }
        let scale = node.base_scale * left.cbrt();
        let rock = Rock {
            id: node.id,
            plant: node.mineral.plant(),
            scale,
            at: node.local,
            mid: node.local + Vec3::Y * (0.55 * scale),
            left,
        };
        commands.spawn((
            Mesh3d(meshes.add(node.mesh)),
            MeshMaterial3d(material.clone()),
            RigidBody::Static,
            Collider::sphere(0.65 * scale),
            CollisionLayers::new(NOT_ANIMALS, LayerMask::ALL),
            CaveMineralNode {
                rock,
                mineral: node.mineral,
                base_scale: node.base_scale,
            },
            Transform::from_translation(node.local).with_scale(Vec3::splat(scale)),
            ChildOf(root),
        ));
    }
}

/// Shrinks or despawns cave mineral nodes whenever a matching [`RockTaken`] blow is recorded.
pub fn sync_taken_nodes(
    mut commands: Commands,
    taken: Res<Taken>,
    mut told: MessageReader<RockTaken>,
    mut nodes: Query<(Entity, &mut CaveMineralNode, &mut Transform)>,
) {
    let ids: Vec<RockId> = told.read().map(|m| m.id).collect();
    if ids.is_empty() {
        return;
    }
    for (entity, mut node, mut tf) in &mut nodes {
        if !ids.contains(&node.rock.id) {
            continue;
        }
        let left = taken.left(node.rock.id);
        if left <= 0.0 {
            commands.entity(entity).try_despawn();
        } else {
            node.rock.left = left;
            node.rock.scale = node.base_scale * left.cbrt();
            tf.scale = Vec3::splat(node.rock.scale);
        }
    }
}
