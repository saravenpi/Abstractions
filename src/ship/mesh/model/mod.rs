//! Optional `.glb` PBR override loader for the player ship (`assets/models/ship.glb`).
//!
//! When `models/ship.glb` exists on disk, named hull, canopy, leg and cockpit nodes swap into
//! [`Looks`] once loaded, and red accents on materials and base-colour textures shift toward warm
//! orange to match the spacesuit. When the file is absent, the procedural ship runs untouched.

mod apply;

use bevy::asset::LoadState;
use bevy::ecs::system::SystemParam;
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use super::Looks;
use crate::skin::{
    GltfStores, HandleSwaps, asset_exists, gltf_ready, rewrite_mats, rewrite_meshes,
    shift_red_to_orange_rgba,
};

/// Asset-relative path to the optional ship override model.
const PATH: &str = "models/ship.glb";

/// Tracks the loading state and pending base-colour texture tint shifts for `ship.glb`.
#[derive(Resource, Debug)]
pub(in crate::ship) struct ShipModel {
    /// Handle to the root glTF asset.
    handle: Handle<Gltf>,
    /// Whether meshes and materials from `handle` have been swapped into [`Looks`].
    applied: bool,
    /// Base-colour images still waiting to load so their red accents can be shifted to orange.
    pending_images: Vec<Handle<Image>>,
}

/// Mutable ship asset stores and spawned mesh/material queries updated once `ship.glb` loads.
#[derive(SystemParam)]
pub(super) struct ShipStores<'w, 's> {
    /// Asset server, used to check image load status.
    server: Res<'w, AssetServer>,
    /// Mesh assets.
    meshes: ResMut<'w, Assets<Mesh>>,
    /// Standard material assets.
    materials: ResMut<'w, Assets<StandardMaterial>>,
    /// Image assets.
    images: ResMut<'w, Assets<Image>>,
    /// Spawned mesh handles in the world.
    mesh_3d: Query<'w, 's, &'static mut Mesh3d>,
    /// Spawned material handles in the world.
    mat_3d: Query<'w, 's, &'static mut MeshMaterial3d<StandardMaterial>>,
}

/// Registers the ship `.glb` override systems when glTF asset stores exist.
pub(in crate::ship) fn plugin(app: &mut App) {
    app.add_systems(Startup, load_model.run_if(gltf_ready))
        .add_systems(
            Update,
            apply_model.run_if(
                resource_exists::<ShipModel>
                    .and_then(resource_exists::<Looks>)
                    .and_then(gltf_ready)
                    .and_then(resource_exists::<Assets<Mesh>>)
                    .and_then(resource_exists::<Assets<StandardMaterial>>)
                    .and_then(resource_exists::<Assets<Image>>),
            ),
        );
}

/// Starts loading `models/ship.glb` at startup if the file exists on disk.
fn load_model(mut commands: Commands, server: Res<AssetServer>) {
    if !asset_exists(PATH) {
        return;
    }
    commands.insert_resource(ShipModel {
        handle: server.load(PATH),
        applied: false,
        pending_images: Vec::new(),
    });
}

/// Shifts red-accent pixels to orange on any pending RGBA8 base-colour images once loaded.
fn shift_images(
    pending: &mut Vec<Handle<Image>>,
    server: &AssetServer,
    images: &mut Assets<Image>,
) {
    pending.retain(|handle| {
        if let Some(mut image) = images.get_mut(handle) {
            let rgba8 = matches!(
                image.texture_descriptor.format,
                TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm
            );
            if rgba8 && let Some(data) = image.data.as_mut() {
                shift_red_to_orange_rgba(data);
            }
            return false;
        }
        !matches!(server.load_state(handle), LoadState::Failed(_))
    });
}

/// Applies loaded glTF parts into `looks` and rewrites already-spawned ship entities.
fn apply_loaded(
    loaded: &Gltf,
    gltf: &GltfStores,
    looks: &mut Looks,
    model: &mut ShipModel,
    stores: &mut ShipStores,
) {
    let mut swaps = HandleSwaps::default();
    let hull = apply::apply_skins(
        loaded,
        gltf,
        looks,
        &mut model.pending_images,
        (&mut stores.meshes, &mut stores.materials, &mut swaps),
    );
    apply::apply_extras(
        loaded,
        gltf,
        looks,
        &mut model.pending_images,
        (&mut stores.meshes, &mut stores.materials, &mut swaps, hull),
    );
    rewrite_meshes(&swaps.meshes, &mut stores.mesh_3d);
    rewrite_mats(&swaps.mats, &mut stores.mat_3d);
}

/// Applies `models/ship.glb` to [`Looks`] and spawned ship parts once loaded, then cleans up.
fn apply_model(
    mut commands: Commands,
    mut model: ResMut<ShipModel>,
    mut looks: ResMut<Looks>,
    gltf: GltfStores,
    mut stores: ShipStores,
) {
    if matches!(
        stores.server.load_state(&model.handle),
        LoadState::Failed(_)
    ) {
        commands.remove_resource::<ShipModel>();
        return;
    }
    if !model.applied
        && let Some(loaded) = gltf.files.get(&model.handle)
    {
        model.applied = true;
        apply_loaded(loaded, &gltf, &mut looks, &mut model, &mut stores);
    }
    shift_images(
        &mut model.pending_images,
        &stores.server,
        &mut stores.images,
    );
    if model.applied && model.pending_images.is_empty() {
        commands.remove_resource::<ShipModel>();
    }
}
