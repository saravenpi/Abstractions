//! Optional `.glb` model loading helpers: disk checks, named-node lookup and material
//! conversion for Bevy 0.20 `Gltf` assets.

use std::path::Path;

use bevy::ecs::system::SystemParam;
use bevy::gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode};
use bevy::pbr::gltf::standard_material_from_gltf_material;
use bevy::prelude::*;

/// Read-only glTF asset stores needed to inspect loaded nodes, meshes and materials.
#[derive(SystemParam)]
pub struct GltfStores<'w> {
    /// Root glTF assets.
    pub files: Res<'w, Assets<Gltf>>,
    /// glTF node assets.
    pub nodes: Res<'w, Assets<GltfNode>>,
    /// glTF mesh assets.
    pub meshes: Res<'w, Assets<GltfMesh>>,
    /// glTF material assets.
    pub materials: Res<'w, Assets<GltfMaterial>>,
}

/// Recorded `(old, new)` handle replacements so already-spawned entities update in place.
#[derive(Default)]
pub struct HandleSwaps {
    /// `(old, new)` mesh handle pairs.
    pub meshes: Vec<(Handle<Mesh>, Handle<Mesh>)>,
    /// `(old, new)` material handle pairs.
    pub mats: Vec<(Handle<StandardMaterial>, Handle<StandardMaterial>)>,
}

/// Returns whether `rel_path` exists under `assets/` relative to the working directory or the
/// running executable, so missing `.glb` overrides never trigger asset-load error logs.
pub fn asset_exists(rel_path: &str) -> bool {
    if Path::new("assets").join(rel_path).is_file() {
        return true;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Some(dir) = exe.parent() else {
        return false;
    };
    dir.join("assets").join(rel_path).is_file()
        || dir
            .parent()
            .is_some_and(|up| up.join("Resources/assets").join(rel_path).is_file())
}

/// Run condition: the asset server and all glTF asset stores are registered in the world.
pub fn gltf_ready(
    server: Option<Res<AssetServer>>,
    files: Option<Res<Assets<Gltf>>>,
    nodes: Option<Res<Assets<GltfNode>>>,
    meshes: Option<Res<Assets<GltfMesh>>>,
    materials: Option<Res<Assets<GltfMaterial>>>,
) -> bool {
    server.is_some()
        && files.is_some()
        && nodes.is_some()
        && meshes.is_some()
        && materials.is_some()
}

/// Walks `handle` and up to `depth` child levels to return its first primitive mesh and material.
fn node_mesh(
    handle: &Handle<GltfNode>,
    nodes: &Assets<GltfNode>,
    meshes: &Assets<GltfMesh>,
    depth: u8,
) -> Option<(Handle<Mesh>, Option<Handle<GltfMaterial>>)> {
    let node = nodes.get(handle)?;
    if let Some(prim) = node
        .mesh
        .as_ref()
        .and_then(|m| meshes.get(m))
        .and_then(|m| m.primitives.first())
    {
        return Some((prim.mesh.clone(), prim.material.clone()));
    }
    if depth == 0 {
        return None;
    }
    node.children
        .iter()
        .find_map(|child| node_mesh(child, nodes, meshes, depth - 1))
}

/// Looks up `name` (exact, then case-insensitive) in `gltf.named_nodes` or `gltf.named_meshes`
/// and returns its first primitive `(Handle<Mesh>, Option<Handle<GltfMaterial>>)`.
pub fn resolve_named_part(
    gltf: &Gltf,
    gltf_nodes: &Assets<GltfNode>,
    gltf_meshes: &Assets<GltfMesh>,
    name: &str,
) -> Option<(Handle<Mesh>, Option<Handle<GltfMaterial>>)> {
    let node = gltf.named_nodes.get(name).or_else(|| {
        gltf.named_nodes
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, h)| h)
    });
    if let Some(hit) = node.and_then(|h| node_mesh(h, gltf_nodes, gltf_meshes, 8)) {
        return Some(hit);
    }
    let mesh = gltf.named_meshes.get(name).or_else(|| {
        gltf.named_meshes
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, h)| h)
    })?;
    gltf_meshes
        .get(mesh)?
        .primitives
        .first()
        .map(|p| (p.mesh.clone(), p.material.clone()))
}

/// Returns the first primitive `(Handle<Mesh>, Option<Handle<GltfMaterial>>)` in `gltf`.
pub fn first_mesh(
    gltf: &Gltf,
    gltf_meshes: &Assets<GltfMesh>,
) -> Option<(Handle<Mesh>, Option<Handle<GltfMaterial>>)> {
    gltf.meshes
        .iter()
        .filter_map(|h| gltf_meshes.get(h))
        .find_map(|m| m.primitives.first())
        .map(|p| (p.mesh.clone(), p.material.clone()))
}

/// Converts a loaded [`GltfMaterial`] handle into a [`StandardMaterial`] handle in `materials`.
pub fn into_standard_material(
    handle: &Handle<GltfMaterial>,
    gltf_materials: &Assets<GltfMaterial>,
    materials: &mut Assets<StandardMaterial>,
) -> Option<Handle<StandardMaterial>> {
    let gltf_mat = gltf_materials.get(handle)?;
    Some(materials.add(standard_material_from_gltf_material(gltf_mat)))
}

/// Replaces any spawned [`Mesh3d`] matching an old handle in `pairs` with its new handle.
pub fn rewrite_meshes(pairs: &[(Handle<Mesh>, Handle<Mesh>)], query: &mut Query<&mut Mesh3d>) {
    if pairs.is_empty() {
        return;
    }
    for mut current in query.iter_mut() {
        if let Some((_, next)) = pairs.iter().find(|(old, _)| *old == current.0) {
            current.0 = next.clone();
        }
    }
}

/// Replaces any spawned [`MeshMaterial3d`] matching an old handle in `pairs` with its new handle.
pub fn rewrite_mats(
    pairs: &[(Handle<StandardMaterial>, Handle<StandardMaterial>)],
    query: &mut Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    if pairs.is_empty() {
        return;
    }
    for mut current in query.iter_mut() {
        if let Some((_, next)) = pairs.iter().find(|(old, _)| *old == current.0) {
            current.0 = next.clone();
        }
    }
}
