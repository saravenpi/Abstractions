//! Optional `.glb` PBR override loader for the player avatar (`assets/models/avatar.glb`).
//!
//! When `models/avatar.glb` exists on disk, each named `Seg` node and `Visor` swaps its mesh
//! and material into [`Looks`]. Any unmatched segment keeps its procedural mesh and material.

use bevy::asset::LoadState;
use bevy::ecs::system::SystemParam;
use bevy::gltf::Gltf;
use bevy::prelude::*;

use super::Looks;
use super::animate::Bone;
use super::rig::Seg;
use crate::skin::{
    GltfStores, HandleSwaps, asset_exists, gltf_ready, into_standard_material, resolve_named_part,
    rewrite_meshes,
};

/// Asset-relative path to the optional avatar override model.
const PATH: &str = "models/avatar.glb";

/// Handle to the pending `avatar.glb` glTF asset.
#[derive(Resource, Debug)]
struct AvatarModel(Handle<Gltf>);

/// Spawned avatar mesh/material queries and material store updated once `avatar.glb` loads.
#[derive(SystemParam)]
pub struct AvatarStores<'w, 's> {
    /// Asset server, used to check load failure.
    server: Res<'w, AssetServer>,
    /// Standard material assets.
    materials: ResMut<'w, Assets<StandardMaterial>>,
    /// Read-only bone markers for locating far LOD children.
    bones: Query<'w, 's, &'static Bone>,
    /// Spawned mesh handles in the world.
    mesh_3d: Query<'w, 's, &'static mut Mesh3d>,
    /// Spawned material handles in the world, with optional bone or parent link.
    mat_3d: Query<
        'w,
        's,
        (
            &'static mut MeshMaterial3d<StandardMaterial>,
            Option<&'static Bone>,
            Option<&'static ChildOf>,
        ),
    >,
}

/// Registers the avatar `.glb` override systems when glTF asset stores exist.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, load_model.run_if(gltf_ready))
        .add_systems(
            Update,
            apply_model.run_if(
                resource_exists::<AvatarModel>
                    .and_then(resource_exists::<Looks>)
                    .and_then(gltf_ready)
                    .and_then(resource_exists::<Assets<StandardMaterial>>),
            ),
        );
}

/// Starts loading `models/avatar.glb` at startup if the file exists on disk.
fn load_model(mut commands: Commands, server: Res<AssetServer>) {
    if !asset_exists(PATH) {
        return;
    }
    commands.insert_resource(AvatarModel(server.load(PATH)));
}

/// Swaps matched `Seg` node meshes and materials into `looks` and returns old/new mesh pairs.
fn swap_segments(
    gltf: &Gltf,
    gltf_stores: &GltfStores,
    looks: &mut Looks,
    materials: &mut Assets<StandardMaterial>,
) -> HandleSwaps {
    let mut swaps = HandleSwaps::default();
    for seg in Seg::ALL {
        let Some((mesh, gltf_mat)) =
            resolve_named_part(gltf, &gltf_stores.nodes, &gltf_stores.meshes, seg.name())
        else {
            continue;
        };
        let i = seg as usize;
        swaps.meshes.push((looks.segments[i].clone(), mesh.clone()));
        swaps.meshes.push((looks.far[i].clone(), mesh.clone()));
        looks.segments[i] = mesh.clone();
        looks.far[i] = mesh;
        if let Some(mat) = gltf_mat
            .as_ref()
            .and_then(|h| into_standard_material(h, &gltf_stores.materials, materials))
        {
            looks.materials[i] = Some(mat.clone());
            if seg == Seg::Head {
                looks.helmet = mat;
            }
        }
    }
    swaps
}

/// Swaps an optional `Visor` node mesh and glass material into `looks`.
fn swap_visor(
    gltf: &Gltf,
    gltf_stores: &GltfStores,
    looks: &mut Looks,
    materials: &mut Assets<StandardMaterial>,
    swaps: &mut HandleSwaps,
) {
    let Some((mesh, gltf_mat)) =
        resolve_named_part(gltf, &gltf_stores.nodes, &gltf_stores.meshes, "Visor")
    else {
        return;
    };
    swaps.meshes.push((looks.visor.clone(), mesh.clone()));
    looks.visor = mesh;
    if let Some(mat) = gltf_mat
        .as_ref()
        .and_then(|h| into_standard_material(h, &gltf_stores.materials, materials))
    {
        swaps.mats.push((looks.glass.clone(), mat.clone()));
        looks.glass = mat;
    }
}

/// Updates already-spawned bone, far-LOD and visor materials from `looks` and `mats`.
fn rewrite_mats(
    mats: &[(Handle<StandardMaterial>, Handle<StandardMaterial>)],
    looks: &Looks,
    stores: &mut AvatarStores,
) {
    for (mut current, bone, parent) in stores.mat_3d.iter_mut() {
        let seg = bone
            .copied()
            .or_else(|| parent.and_then(|p| stores.bones.get(p.parent()).ok().copied()));
        if let Some(Bone(seg)) = seg
            && let Some(mat) = &looks.materials[seg as usize]
        {
            current.0 = mat.clone();
        } else if let Some((_, next)) = mats.iter().find(|(old, _)| *old == current.0) {
            current.0 = next.clone();
        }
    }
}

/// Applies `models/avatar.glb` to [`Looks`] and spawned avatars once loaded, then cleans up.
fn apply_model(
    mut commands: Commands,
    model: Res<AvatarModel>,
    mut looks: ResMut<Looks>,
    gltf: GltfStores,
    mut stores: AvatarStores,
) {
    if matches!(stores.server.load_state(&model.0), LoadState::Failed(_)) {
        commands.remove_resource::<AvatarModel>();
        return;
    }
    let Some(loaded) = gltf.files.get(&model.0) else {
        return;
    };
    let mut swaps = swap_segments(loaded, &gltf, &mut looks, &mut stores.materials);
    swap_visor(loaded, &gltf, &mut looks, &mut stores.materials, &mut swaps);
    rewrite_meshes(&swaps.meshes, &mut stores.mesh_3d);
    rewrite_mats(&swaps.mats, &looks, &mut stores);
    commands.remove_resource::<AvatarModel>();
}
