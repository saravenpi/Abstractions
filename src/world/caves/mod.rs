//! Procedural subterranean caves: a deterministic planner that reads the ground for the kind of cave
//! and the slope for its mouth, a merged shell and trimesh collider built off the main thread,
//! bioluminescent flora, pooled natural lighting, deep mineral nodes, and cave fauna streaming.

mod alcove;
mod branch;
mod buf;
mod build;
mod details;
mod entrance;
pub mod fauna;
mod floor;
pub mod flora;
pub mod kind;
mod layout;
mod lights;
mod mesh;
mod minerals;
pub mod mouth;
mod ore;
pub mod plan;
pub mod props;
#[cfg(test)]
mod rig;
mod ring;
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
mod tests_kind;
#[cfg(test)]
mod tests_mouth;
#[cfg(test)]
mod tests_ore;
#[cfg(test)]
mod tests_shape;
#[cfg(test)]
mod tests_shelter;
#[cfg(test)]
mod tests_smooth;
mod tube;
mod tune;

use std::collections::HashMap;

use bevy::math::DVec3;
use bevy::prelude::*;
use bevy::tasks::Task;

use build::{Built, speck};
pub use minerals::CaveMineralNode;
pub use plan::{CAVE_CELL, CaveBiome, CaveId, CavePlan, CavePortal, SpineNode, caves_near};
pub use shelter::{inside, keep_rim};

use crate::render::Warm;
use crate::screens::Screen;
use crate::universe::BodyId;
use crate::world::mesh::Frame as ChunkFrame;
use crate::world::rocks::{Mineral, RockTaken};

/// One currently streamed cave instance in the world.
struct LoadedCave {
    /// Root entity carrying [`crate::space::Placed`] for automatic origin rebasing.
    root: Entity,
    /// Entrance center in planet frame metres.
    entry_planet: DVec3,
    /// Tangent frame of the cave root.
    frame: ChunkFrame,
    /// Spawned cave creature entities.
    fauna: Vec<Entity>,
    /// Deterministic layout used for lazy fauna streaming.
    plan: CavePlan,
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
    /// Shared subterranean rock material using vertex colours.
    shell_mat: Option<Handle<StandardMaterial>>,
    /// Shared mineral ore material using vertex colours.
    mineral_mat: Option<Handle<StandardMaterial>>,
    /// Glowing material of the crystals of each mineral, made once.
    glows: HashMap<Mineral, Handle<StandardMaterial>>,
}

/// Clears active cave tracking when returning to the title screen: the caves still building are
/// dropped, which cancels their tasks.
fn clear_caves(mut active: ResMut<ActiveCaves>) {
    active.loaded.clear();
    active.building.clear();
    active.planet = None;
    active.scanned = None;
}

/// Hands the cave materials, rock, mineral and flora, and the vertex layout of every cave mesh to
/// the pipeline warm-up, so the first cave the player looks into compiles nothing.
fn warm(
    mut warm: ResMut<Warm>,
    mut active: ResMut<ActiveCaves>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (shell, mineral) = props::shared_materials(&mut active, &mut materials);
    let mesh = meshes.add(speck());
    let glow = materials.add(props::glow_material(LinearRgba::WHITE));
    warm.add(mesh.clone(), shell);
    warm.add(mesh.clone(), mineral);
    warm.add(mesh, glow);
}

/// Registers procedural cave streaming, building, lighting, mineral syncing and cave fauna systems.
/// The caves stream while the world loads too: a body resumed in a cave finds its floor there when
/// play begins.
pub fn plugin(app: &mut App) {
    let warmed = warm
        .run_if(resource_exists::<Warm>)
        .run_if(resource_exists::<Assets<Mesh>>)
        .run_if(resource_exists::<Assets<StandardMaterial>>);
    app.init_resource::<ActiveCaves>()
        .add_systems(OnEnter(Screen::Title), clear_caves)
        .add_systems(Startup, warmed)
        .add_systems(
            Update,
            (
                (
                    stream::scan_caves,
                    stream::finish_caves.run_if(stream::building),
                )
                    .chain()
                    .run_if(resource_exists::<Assets<Mesh>>)
                    .run_if(resource_exists::<Assets<StandardMaterial>>)
                    .run_if(in_state(Screen::Gameplay).or_else(in_state(Screen::Loading))),
                (
                    lights::pulse_cave_lights,
                    minerals::sync_taken_nodes.run_if(on_message::<RockTaken>),
                    fauna::step_cave_fauna,
                )
                    .run_if(in_state(Screen::Gameplay)),
            ),
        );
}
