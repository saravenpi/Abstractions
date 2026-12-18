//! Optional `.glb` PBR override loader for the companion drone (`assets/models/companion.glb`).
//!
//! When `models/companion.glb` exists on disk, `Body` (or the first mesh in the file) and
//! optional `Hand` and `Screen` nodes swap into [`Shapes`], preserving the live animated
//! `Display::face` screen material, antenna tip and thruster glow.

use bevy::asset::LoadState;
use bevy::ecs::system::SystemParam;
use bevy::gltf::Gltf;
use bevy::prelude::*;

use super::shapes::Shapes;
use crate::skin::{
    GltfStores, HandleSwaps, asset_exists, first_mesh, gltf_ready, into_standard_material,
    resolve_named_part, rewrite_mats, rewrite_meshes,
};

/// Asset-relative path to the optional companion override model.
const PATH: &str = "models/companion.glb";

/// Handle to the pending `companion.glb` glTF asset.
#[derive(Resource, Debug)]
struct CompanionModel(Handle<Gltf>);

/// Spawned companion mesh/material queries and material store updated once `companion.glb` loads.
#[derive(SystemParam)]
pub struct CompanionStores<'w, 's> {
    /// Asset server, used to check load failure.
    server: Res<'w, AssetServer>,
    /// Standard material assets.
    materials: ResMut<'w, Assets<StandardMaterial>>,
    /// Spawned mesh handles in the world.
    mesh_3d: Query<'w, 's, &'static mut Mesh3d>,
    /// Spawned material handles in the world.
    mat_3d: Query<'w, 's, &'static mut MeshMaterial3d<StandardMaterial>>,
}

/// Registers the companion `.glb` override systems when glTF asset stores exist.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, load_model.run_if(gltf_ready))
        .add_systems(
            Update,
            apply_model.run_if(
                resource_exists::<CompanionModel>
                    .and_then(resource_exists::<Shapes>)
                    .and_then(gltf_ready)
                    .and_then(resource_exists::<Assets<StandardMaterial>>),
            ),
        );
}

/// Starts loading `models/companion.glb` at startup if the file exists on disk.
fn load_model(mut commands: Commands, server: Res<AssetServer>) {
    if !asset_exists(PATH) {
        return;
    }
    commands.insert_resource(CompanionModel(server.load(PATH)));
}

/// Swaps `Body` (or first mesh), optional `Hand` and optional `Screen` meshes into `shapes`.
fn swap_shapes(
    gltf: &Gltf,
    gltf_stores: &GltfStores,
    shapes: &mut Shapes,
    materials: &mut Assets<StandardMaterial>,
) -> HandleSwaps {
    let mut swaps = HandleSwaps::default();
    if let Some((mesh, gltf_mat)) =
        resolve_named_part(gltf, &gltf_stores.nodes, &gltf_stores.meshes, "Body")
            .or_else(|| first_mesh(gltf, &gltf_stores.meshes))
    {
        swaps.meshes.push((shapes.body[0].clone(), mesh.clone()));
        swaps.meshes.push((shapes.body[1].clone(), mesh.clone()));
        shapes.body = [mesh.clone(), mesh];
        if let Some(mat) = gltf_mat
            .as_ref()
            .and_then(|h| into_standard_material(h, &gltf_stores.materials, materials))
        {
            swaps.mats.push((shapes.shell.clone(), mat.clone()));
            shapes.shell = mat;
        }
    }
    if let Some((mesh, _)) =
        resolve_named_part(gltf, &gltf_stores.nodes, &gltf_stores.meshes, "Hand")
    {
        swaps.meshes.push((shapes.hand[0].clone(), mesh.clone()));
        swaps.meshes.push((shapes.hand[1].clone(), mesh.clone()));
        shapes.hand = [mesh.clone(), mesh];
    }
    if let Some((mesh, _)) =
        resolve_named_part(gltf, &gltf_stores.nodes, &gltf_stores.meshes, "Screen")
    {
        swaps.meshes.push((shapes.screen.clone(), mesh.clone()));
        shapes.screen = mesh;
    }
    swaps
}

/// Applies `models/companion.glb` to [`Shapes`] and spawned companions once loaded, then cleans up.
fn apply_model(
    mut commands: Commands,
    model: Res<CompanionModel>,
    mut shapes: ResMut<Shapes>,
    gltf: GltfStores,
    mut stores: CompanionStores,
) {
    if matches!(stores.server.load_state(&model.0), LoadState::Failed(_)) {
        commands.remove_resource::<CompanionModel>();
        return;
    }
    let Some(loaded) = gltf.files.get(&model.0) else {
        return;
    };
    let swaps = swap_shapes(loaded, &gltf, &mut shapes, &mut stores.materials);
    rewrite_meshes(&swaps.meshes, &mut stores.mesh_3d);
    rewrite_mats(&swaps.mats, &mut stores.mat_3d);
    commands.remove_resource::<CompanionModel>();
}
