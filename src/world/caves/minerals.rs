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
use super::kind::CaveKind;
use super::node::build_node_mesh;
use super::ore::Ores;
use super::plan::CavePlan;
use super::props::node_material;
use super::ring::RING_SIDES;
use super::station::SUB;
use super::tube::{Tube, inward};
use crate::universe::hash::{Rng, child};
use crate::world::NOT_ANIMALS;
use crate::world::rocks::{Mineral, Rock, RockId, RockTaken, Taken};

/// Salt for deterministic cave mineral [`RockId`] values.
const NODE_SALT: u64 = 0x04E5_CA7E_9911_3301;

/// Metres a node sinks into the wall it grows from, so its foot never floats.
const SINK: f32 = 0.12;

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
    /// Its crystal cluster or ore lump.
    mesh: Mesh,
}

/// Builds the mineral nodes of `plan` at `sites`: bigger the deeper they grow. Pure: it runs in the
/// building task.
pub fn build_nodes(plan: &CavePlan, sites: Vec<Site>) -> Vec<NodeBuilt> {
    let sites = sites.into_iter().enumerate();
    sites
        .map(|(idx, site)| {
            let id = RockId(child(plan.seed ^ NODE_SALT, idx as u64));
            let deep = (site.depth / 20.0).min(0.6);
            NodeBuilt {
                id,
                local: site.pos - site.inward * SINK,
                turn: Quat::from_rotation_arc(Vec3::Y, site.inward),
                mineral: site.mineral,
                base_scale: 0.7 + Rng::new(id.0).unit() as f32 * 0.5 + deep,
                mesh: build_node_mesh(site.mineral, id.0),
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
/// left of it, and none that was quarried away. Each takes the lit material of its mineral.
pub fn spawn_cave_minerals(
    commands: &mut Commands,
    nodes: Vec<NodeBuilt>,
    (meshes, active, materials): (
        &mut Assets<Mesh>,
        &mut ActiveCaves,
        &mut Assets<StandardMaterial>,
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
        let shape = vec![(Vec3::Y * 0.5, Quat::IDENTITY, Collider::sphere(0.55))];
        let place = Transform::from_translation(node.local).with_rotation(node.turn);
        commands.spawn((
            MeshMaterial3d(node_material(active, materials, node.mineral)),
            Mesh3d(meshes.add(node.mesh)),
            RigidBody::Static,
            Collider::compound(shape),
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

/// Returns every vertex of the rings of `tubes` a node may grow at, with the way into the cave there
/// and how near it lies to a vein: not by the mouth of the first tube, not in the middle of a floor.
fn candidates(buf: &ShellBuf, tubes: &[&Tube], ores: &Ores) -> Vec<(f32, Vec3, Vec3)> {
    let mut out = Vec::new();
    for (t, tube) in tubes.iter().enumerate() {
        let rings = tube.rings.iter().zip(&tube.stations).enumerate();
        for (_, (ring, station)) in rings.filter(|(k, _)| t > 0 || *k >= 2 * SUB) {
            let walls = ring
                .iter()
                .enumerate()
                .filter(|(s, _)| !(FLOOR_SIDE - 1..=FLOOR_SIDE + 1).contains(s));
            out.extend(walls.map(|(s, &i)| {
                let p = buf.position(i);
                (ores.closeness(p), p, inward(buf, ring, s, station.node.pos))
            }));
        }
    }
    out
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
/// nearest the middle of a vein, [`SPACING`] metres apart at the least. The cave reaches as deep as
/// the rock over its lowest vertex.
pub fn sites(buf: &ShellBuf, tubes: &[&Tube], (ores, plan): (&Ores, &CavePlan)) -> Vec<Site> {
    let mut found = candidates(buf, tubes, ores);
    let lowest = found.iter().map(|c| c.1).min_by(|a, b| a.y.total_cmp(&b.y));
    let deepest = lowest.map_or(0.0, |p| ores.depth(p));
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let want = count(plan, found.len() / (RING_SIDES - 3), deepest);
    let mut out: Vec<Site> = Vec::with_capacity(want);
    for (_, pos, inward) in found {
        if out.len() >= want {
            break;
        }
        if out.iter().all(|site| site.pos.distance(pos) >= SPACING) {
            let (mineral, depth) = (ores.mineral(pos), ores.depth(pos));
            out.push(Site {
                pos,
                inward,
                mineral,
                depth,
            });
        }
    }
    out
}
