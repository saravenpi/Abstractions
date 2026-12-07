//! The mineral nodes of a cave: crystal clusters and ore lumps growing out of its walls, floor and roof
//! where its veins run, see [`super::ore`], as ore shows in the walls of Deep Rock Galactic
//! (<https://deeprockgalactic.fandom.com/wiki/Ores?oldid=2185>): more of them in a longer and deeper
//! cave. Built in the task that builds the cave, spawned once the quarry ledger says what is left. Each
//! carries a [`Rock`], so the pick breaks it up exactly as it breaks a rock of the surface, and the
//! [`Taken`] ledger keeps what was mined in the world file.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::ActiveCaves;
use super::buf::ShellBuf;
use super::flora::rest::Rock as Faces;
use super::kind::CaveKind;
use super::node::{node_hull, variant, whole};
use super::ore::Ores;
use super::plan::CavePlan;
use super::props::{node_material, node_shape};
use super::ring::RING_SIDES;
use super::tube::Tube;
use crate::world::NOT_ANIMALS;
use crate::world::ground::NodeMaterial;
use crate::world::rocks::{Mineral, Rock, RockId, RockTaken, Taken};

mod seat;
mod spots;
#[cfg(test)]
mod tests_rest;

/// Salt for deterministic cave mineral [`RockId`] values.
const NODE_SALT: u64 = 0x04E5_CA7E_9911_3301;

/// Metres two mineral nodes stand apart at the least.
const SPACING: f32 = 3.5;

/// The vertex of a ring in the middle of its floor.
const FLOOR_SIDE: usize = RING_SIDES * 3 / 4;

/// A place on the wall of a cave where a mineral node grows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Site {
    /// Where it grows, on the wall, in the cave frame.
    pub pos: Vec3,
    /// The way into the cave from there.
    pub inward: Vec3,
    /// The mineral of the vein there.
    pub mineral: Mineral,
    /// Metres of rock over it, as the veins count it.
    pub depth: f32,
    /// Where the foot of its node stands, seated on the rock so no part of it hangs in the air.
    pub foot: Vec3,
    /// Its number in the cave, which names its node in the quarry ledger.
    pub idx: usize,
}

/// One quarryable underground mineral boulder or crystal node inside a cave.
#[derive(Component, Debug, Clone, Copy)]
pub struct CaveMineralNode {
    /// Quarryable rock record compatible with [`Taken`] and [`RockTaken`].
    pub rock: Rock,
    /// Original full scale before quarrying shrinkage.
    pub base_scale: f32,
}

/// A mineral node of a cave, built off the main thread, waiting for the quarry ledger to say how much
/// of it is left.
pub struct NodeBuilt {
    /// Stable identifier in the quarry ledger.
    id: RockId,
    /// Position of its foot in the cave frame.
    local: Vec3,
    /// Its turn from growing up to growing into the cave.
    turn: Quat,
    /// The mineral it yields.
    mineral: Mineral,
    /// Full scale before quarrying.
    base_scale: f32,
}

/// Builds the mineral nodes of `plan` at `sites`, seated on its rock: bigger the deeper they grow.
/// Pure: it runs in the building task.
pub fn build_nodes(plan: &CavePlan, sites: Vec<Site>) -> Vec<NodeBuilt> {
    sites
        .into_iter()
        .map(|site| {
            let id = seat::id_of(plan, site.idx);
            NodeBuilt {
                id,
                local: site.foot,
                turn: Quat::from_rotation_arc(Vec3::Y, site.inward),
                mineral: site.mineral,
                base_scale: seat::scale_of(id, site.depth),
            }
        })
        .collect()
}

/// Returns the rock a node built as `node` is mined as, `left` of its mass left, at `scale`.
fn rock_of(node: &NodeBuilt, left: f32, scale: f32) -> Rock {
    Rock {
        id: node.id,
        plant: node.mineral.plant(),
        scale,
        at: node.local,
        mid: node.local + node.turn * Vec3::Y * (0.5 * scale),
        left,
        stone: Some(node.mineral),
    }
}

/// Spawns the mineral `nodes` of a cave as children of `root`, each shrunk to what `taken` says is
/// left of it, broken once it lost half, and none that was quarried away. Each takes the lit material of
/// its mineral and the shared shape it shows.
pub fn spawn_cave_minerals(
    commands: &mut Commands,
    nodes: Vec<NodeBuilt>,
    (meshes, active, materials): (
        &mut Assets<Mesh>,
        &mut ActiveCaves,
        &mut Assets<NodeMaterial>,
    ),
    (taken, root): (&Taken, Entity),
) {
    for node in nodes {
        let left = taken.left(node.id);
        if left <= 0.0 {
            continue;
        }
        let scale = node.base_scale * left.cbrt();
        let rock = rock_of(&node, left, scale);
        let place = Transform::from_translation(node.local).with_rotation(node.turn);
        let form = (node.mineral, variant(node.id.0), whole(left));
        commands.spawn((
            MeshMaterial3d(node_material(active, materials, node.mineral)),
            Mesh3d(node_shape(active, meshes, form)),
            RigidBody::Static,
            node_hull(form.0, form.1, form.2),
            CollisionLayers::new(NOT_ANIMALS, LayerMask::ALL),
            CaveMineralNode {
                rock,
                base_scale: node.base_scale,
            },
            place.with_scale(Vec3::splat(scale)),
            ChildOf(root),
        ));
    }
}

/// Returns the shape a node shows once it keeps `left` of its mass, when that differs from the shape it
/// showed: the broken one once it lost half. Nothing while it keeps its shape.
fn reshaped(node: &CaveMineralNode, left: f32) -> Option<(Mineral, usize, bool)> {
    let mineral = node.rock.stone?;
    let now = whole(left);
    (whole(node.rock.left) != now).then(|| (mineral, variant(node.rock.id.0), now))
}

/// Shrinks or despawns cave mineral nodes whenever a matching [`RockTaken`] blow is recorded, and swaps
/// the shape and collider of a node for its broken ones once it lost half its mass.
pub fn sync_taken_nodes(
    mut commands: Commands,
    (taken, mut active, mut meshes): (Res<Taken>, ResMut<ActiveCaves>, ResMut<Assets<Mesh>>),
    mut told: MessageReader<RockTaken>,
    mut nodes: Query<(Entity, &mut CaveMineralNode, &mut Transform, &mut Mesh3d)>,
) {
    let ids: Vec<RockId> = told.read().map(|m| m.id).collect();
    if ids.is_empty() {
        return;
    }
    for (entity, mut node, mut tf, mut drawn) in &mut nodes {
        if !ids.contains(&node.rock.id) {
            continue;
        }
        let left = taken.left(node.rock.id);
        if left <= 0.0 {
            commands.entity(entity).try_despawn();
            continue;
        }
        if let Some(form) = reshaped(&node, left) {
            drawn.0 = node_shape(&mut active, &mut meshes, form);
            commands
                .entity(entity)
                .insert(node_hull(form.0, form.1, form.2));
        }
        node.rock.left = left;
        node.rock.scale = node.base_scale * left.cbrt();
        tf.scale = Vec3::splat(node.rock.scale);
    }
}

/// Returns how many mineral nodes the cave of `plan` grows along `rings` rings reaching `deepest`
/// metres of rock: one per four rings and one per three metres of depth, more in a crystal grotto.
fn count(plan: &CavePlan, rings: usize, deepest: f32) -> usize {
    let base = rings as f32 / 4.0 + deepest / 3.0;
    let grotto = if plan.kind == CaveKind::Grotto {
        1.4
    } else {
        1.0
    };
    (base * grotto).clamp(8.0, 28.0) as usize
}

/// Returns the sites of the mineral nodes of the cave of `plan` on the rings of `tubes`: the vertices
/// nearest the middle of a vein, [`SPACING`] metres apart at the least, none by a window `open`
/// leaves in the main tube, each where its node fits on the rock. The cave reaches as deep as the
/// rock over its lowest vertex.
pub fn sites(
    buf: &ShellBuf,
    tubes: &[&Tube],
    (ores, plan): (&Ores, &CavePlan),
    open: &dyn Fn(usize, usize) -> bool,
) -> Vec<Site> {
    let mut found = spots::candidates(buf, tubes, (ores, open));
    let lowest = found.iter().map(|c| c.1).min_by(|a, b| a.y.total_cmp(&b.y));
    let deepest = lowest.map_or(0.0, |p| ores.depth(p));
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let want = count(plan, found.len() / (RING_SIDES - 3), deepest);
    let (mut taken, mut out) = (Vec::with_capacity(want), Vec::with_capacity(want));
    let rock = Faces::from_buf(buf);
    for (_, pos, inward, window) in found {
        if taken.len() >= want {
            break;
        }
        if taken.iter().all(|at: &Vec3| at.distance(pos) >= SPACING) {
            let (mineral, depth) = (ores.mineral(pos), ores.depth(pos));
            let (idx, foot) = (taken.len(), pos);
            let site = Site {
                pos,
                inward,
                mineral,
                depth,
                foot,
                idx,
            };
            taken.push(pos);
            if !window {
                out.extend(seat::seated(&rock, plan, site));
            }
        }
    }
    out
}
