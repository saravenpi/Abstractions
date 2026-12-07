//! Building a cave off the main thread. Everything that takes time, the layout with its ground
//! samples, the rim of the mouth, the shell mesh with its veins, its trimesh collider with its tree
//! and fixed internal edges, the flora and the mineral meshes, is built in a task of the async compute
//! pool.
//! The main thread only puts the finished parts in the world, a few per frame, as the Bevy async
//! compute example does: <https://docs.rs/bevy/0.17.3/src/async_compute/async_compute.rs.html>.

use std::collections::HashMap;

use avian3d::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::math::DVec3;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::tasks::{
    AsyncComputeTaskPool, Task, TaskPool, block_on, futures_lite::future::poll_once,
};

use super::flora::build_flora;
use super::flora::shroom::Fungus;
use super::lights::{Lamp, lamps};
use super::look::{bury, dress};
use super::mesh::build_cave_shell;
use super::minerals::{NodeBuilt, build_nodes};
use super::mouth::rim;
use super::ore::Ores;
use super::plan::{CaveId, CavePlan, CavePortal, build_plan};
use super::props::cave_accent;
use crate::world::Terrain;
use crate::world::mesh::Frame;

/// The parts of one cave, built and waiting to be put in the world.
pub struct Built {
    /// Its layout.
    pub plan: CavePlan,
    /// The tangent frame of its entrance.
    pub frame: Frame,
    /// Its entrance centre in planet metres.
    pub entry_planet: DVec3,
    /// The shell mesh, joined to the ground at the mouth.
    pub shell: Mesh,
    /// The trimesh collider of the shell.
    pub collider: Collider,
    /// The roots hanging from its roof, drawn in the flesh material.
    pub flora: Mesh,
    /// The merged crystal spires and tide pool.
    pub crystals: Mesh,
    /// The glow of the flora.
    pub glow: LinearRgba,
    /// The clusters of giant fungi, each on its own.
    pub fungi: Vec<Fungus>,
    /// The deep mineral nodes.
    pub nodes: Vec<NodeBuilt>,
    /// The lights, each stopping short of the ground over the cave.
    pub lamps: Vec<Lamp>,
}

/// Builds every part of the cave of `portal` in `terrain`, the view `portal` was found in. Pure: it
/// runs in a task, and the same portal always builds the same cave.
pub fn build(terrain: &Terrain, portal: CavePortal) -> Built {
    let plan = build_plan(terrain, portal);
    let frame = Frame::at(terrain, plan.entry_xz);
    let entry_planet = terrain.embed(plan.entry_xz.x, plan.entry_y, plan.entry_xz.y);
    let ores = Ores::new(terrain, &frame);
    let shell = build_cave_shell(&plan, &rim(terrain, &plan, &frame), &ores);
    let accent = cave_accent(terrain.globe(), &frame, &plan);
    let flora = build_flora(&plan, accent);
    let nodes = build_nodes(&plan, shell.sites);
    let lamps = lamps(terrain, &plan);
    Built {
        plan,
        frame,
        entry_planet,
        shell: dress(shell.mesh),
        collider: shell.collider,
        flora: flora.hanging,
        crystals: flora.crystals,
        glow: flora.glow,
        fungi: flora.fungi,
        nodes,
        lamps,
    }
}

/// Starts building the cave of `portal`, found in `terrain`, on the async compute pool.
pub fn start(terrain: &Terrain, portal: CavePortal) -> Task<Built> {
    let view = terrain.clone();
    let pool = AsyncComputeTaskPool::get_or_init(TaskPool::default);
    pool.spawn(async move { build(&view, portal) })
}

/// Takes finished caves out of `building`: at most `most` that are done, or with `wait` every one,
/// waiting for those still building, as a loading screen may.
pub fn take_ready(
    building: &mut HashMap<CaveId, Task<Built>>,
    most: usize,
    wait: bool,
) -> Vec<Built> {
    let mut out = Vec::new();
    building.retain(|_, task| {
        if !wait && out.len() >= most {
            return true;
        }
        let done = match wait {
            true => Some(block_on(&mut *task)),
            false => block_on(poll_once(&mut *task)),
        };
        match done {
            Some(built) => {
                out.push(built);
                false
            }
            None => true,
        }
    });
    out
}

/// Returns one tiny triangle with the vertex layout of a cave shell, positions, normals, colours and
/// the attributes of rock under the ground, for the pipeline warm-up.
pub fn speck() -> Mesh {
    let mut speck = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0, 1.0, 1.0, 1.0]; 3])
    .with_inserted_indices(Indices::U32(vec![0, 1, 2]));
    bury(&mut speck, &[[0.0, 0.0, 1.0]; 3]);
    speck
}
