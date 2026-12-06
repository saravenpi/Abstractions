//! Procedural subterranean caves: a deterministic planner that reads the ground for the kind of cave
//! and the slope for its mouth, a merged shell and trimesh collider built off the main thread,
//! bioluminescent flora, pooled natural lighting and deep mineral nodes. Each cave root carries its
//! plan as a [`Cavern`], which the fauna read to people it.

mod alcove;
mod apron;
mod band;
mod branch;
mod buf;
mod build;
mod details;
mod entrance;
mod flesh;
mod floor;
pub mod flora;
mod fungi;
mod keep;
pub mod kind;
mod layout;
mod lights;
mod lip;
mod look;
mod mesh;
mod minerals;
pub mod mouth;
pub mod node;
mod ore;
pub mod plan;
pub mod props;
#[cfg(test)]
mod rig;
mod ring;
mod room;
mod shade;
mod shape;
mod shelter;
mod site;
mod station;
mod stream;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_build;
#[cfg(test)]
mod tests_flank;
#[cfg(test)]
mod tests_floor;
#[cfg(test)]
mod tests_keep;
#[cfg(test)]
mod tests_kind;
#[cfg(test)]
mod tests_lights;
#[cfg(test)]
mod tests_lip;
#[cfg(test)]
mod tests_look;
#[cfg(test)]
mod tests_mouth;
#[cfg(test)]
mod tests_node;
#[cfg(test)]
mod tests_ore;
#[cfg(test)]
mod tests_shade;
#[cfg(test)]
mod tests_shape;
#[cfg(test)]
mod tests_shelter;
#[cfg(test)]
mod tests_slab;
#[cfg(test)]
mod tests_smooth;
#[cfg(test)]
mod tests_stones;
mod tube;
mod tune;

use std::collections::HashMap;

use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::tasks::Task;

#[cfg(test)]
pub(crate) use build::build as build_cave;
use build::{Built, speck};
pub use fungi::CaveFungus;
pub use keep::{keeps, plugs};
pub use lip::{keeps_grass, rockiness};
pub use minerals::CaveMineralNode;
#[cfg(test)]
pub(crate) use ore::Ores;
pub use plan::{CAVE_CELL, CaveBiome, CaveId, CavePlan, CavePortal, SpineNode, caves_near};
pub use shelter::{inside, keep_rim, skirt_room};

use crate::render::Warm;
use crate::screens::Screen;
use crate::universe::BodyId;
use crate::world::ground::NodeMaterial;
use crate::world::propmesh::{Plant, big_mesh};
use crate::world::props::PropAssets;
use crate::world::rocks::{Mineral, RockTaken};

/// The plan of the cave whose root carries it. The root is placed on the frame of the cave, so a
/// place of the plan is a place under the root.
#[derive(Component, Debug, Clone)]
pub struct Cavern(pub CavePlan);

/// The shell of a cave: its rock, which a pick strikes and no dig opens.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaveRock;

/// The systems that stream caves in and out: what reads [`Cavern`] runs after them, so it never
/// meets a cave despawned this frame.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CaveStream;

/// One currently streamed cave instance in the world.
struct LoadedCave {
    /// Root entity carrying [`crate::space::Placed`] for automatic origin rebasing.
    root: Entity,
    /// Entrance center in planet frame metres.
    entry_planet: DVec3,
}

/// Resource tracking streamed caves and shared cave materials.
#[derive(Resource, Default)]
pub struct ActiveCaves {
    /// Planet body currently streamed.
    planet: Option<BodyId>,
    /// Active caves keyed by [`CaveId`].
    loaded: HashMap<CaveId, LoadedCave>,
    /// Caves building in tasks, keyed by [`CaveId`].
    building: HashMap<CaveId, Task<Built>>,
    /// Planet position of the player at the last scan, or nothing when a scan is due.
    scanned: Option<DVec3>,
    /// Material of the nodes of each mineral, made once.
    nodes: HashMap<Mineral, Handle<NodeMaterial>>,
    /// Mesh of each shape of a node, by mineral, variant and whole, made once.
    shapes: HashMap<(Mineral, usize, bool), Handle<Mesh>>,
}

/// Clears active cave tracking when returning to the title screen: the caves still building are
/// dropped, which cancels their tasks.
fn clear_caves(mut active: ResMut<ActiveCaves>) {
    active.loaded.clear();
    active.building.clear();
    active.planet = None;
    active.scanned = None;
}

/// Puts the grey ramp of the mineral nodes in the image store, once.
fn keep_ramp(mut images: ResMut<Assets<Image>>) {
    let _ = images.insert(&props::RAMP, node::ramp());
}

/// Hands the cave materials, the ground material of the rock, mineral and flora, and the vertex layouts
/// of the cave meshes to the pipeline warm-up, so the first cave the player looks into compiles nothing;
/// and the layout of a marked rock of the land, so the first chunk with one compiles nothing either.
fn warm(
    mut warm: ResMut<Warm>,
    (mut active, assets): (ResMut<ActiveCaves>, Option<Res<PropAssets>>),
    mut meshes: ResMut<Assets<Mesh>>,
    (mut materials, mut stones): (
        ResMut<Assets<StandardMaterial>>,
        ResMut<Assets<NodeMaterial>>,
    ),
) {
    let lit = props::node_material(&mut active, &mut stones, Mineral::Quartz);
    let glow = materials.add(props::glow_material(LinearRgba::WHITE));
    let node = props::node_shape(&mut active, &mut meshes, (Mineral::Quartz, 0, true));
    if let Some(assets) = assets {
        warm.add(meshes.add(speck()), assets.material.clone());
        let rock = meshes.add(big_mesh(Plant::Quartz as usize, 0));
        warm.add(rock, assets.material.clone());
    }
    warm.add(node.clone(), glow);
    warm.add(node, lit);
}

/// Registers the warm-up, once the ground material is made, and the grey ramp of the nodes, at startup.
fn startup(app: &mut App) {
    let warmed = warm
        .after(crate::world::chunks::setup_assets)
        .run_if(resource_exists::<Warm>)
        .run_if(resource_exists::<Assets<Mesh>>)
        .run_if(resource_exists::<Assets<StandardMaterial>>)
        .run_if(resource_exists::<Assets<NodeMaterial>>);
    let ramp = keep_ramp.run_if(resource_exists::<Assets<Image>>);
    app.add_systems(Startup, (warmed, ramp));
}

/// Registers procedural cave streaming, building, lighting and mineral syncing.
/// The caves stream while the world loads too: a body resumed in a cave finds its floor there when
/// play begins.
pub fn plugin(app: &mut App) {
    startup(app);
    app.init_resource::<ActiveCaves>()
        .add_plugins((shade::plugin, flesh::plugin))
        .add_systems(OnEnter(Screen::Title), clear_caves)
        .add_systems(
            Update,
            (
                (
                    stream::scan_caves,
                    stream::finish_caves.run_if(stream::building),
                )
                    .chain()
                    .in_set(CaveStream)
                    .run_if(resource_exists::<Assets<Mesh>>)
                    .run_if(resource_exists::<Assets<StandardMaterial>>)
                    .run_if(resource_exists::<Assets<NodeMaterial>>)
                    .run_if(in_state(Screen::Gameplay).or_else(in_state(Screen::Loading))),
                (
                    lights::pulse_cave_lights,
                    minerals::sync_taken_nodes
                        .run_if(on_message::<RockTaken>)
                        .run_if(resource_exists::<Assets<Mesh>>),
                    fungi::sync_picked_fungi.run_if(on_message::<RockTaken>),
                )
                    .run_if(in_state(Screen::Gameplay)),
            ),
        );
}
