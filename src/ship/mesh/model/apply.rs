//! Mesh and material slot swapping for `ship.glb` overrides.

use bevy::asset::RenderAssetUsages;
use bevy::gltf::{Gltf, GltfMaterial};
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

use crate::ship::mesh::{Looks, Skin};
use crate::skin::{
    GltfStores, HandleSwaps, first_mesh, into_standard_material, resolve_named_part,
    shift_red_to_orange,
};

/// Swaps one resolved `(mesh, material)` pair into `target`, shifting red accents on the material.
fn swap_part(
    part: (Handle<Mesh>, Option<Handle<GltfMaterial>>),
    target: (&mut Handle<Mesh>, &mut Handle<StandardMaterial>),
    (gltf_mats, materials, pending): (
        &Assets<GltfMaterial>,
        &mut Assets<StandardMaterial>,
        &mut Vec<Handle<Image>>,
    ),
    swaps: &mut HandleSwaps,
) {
    swaps.meshes.push((target.0.clone(), part.0.clone()));
    *target.0 = part.0;
    let Some(handle) = part
        .1
        .as_ref()
        .and_then(|h| into_standard_material(h, gltf_mats, materials))
    else {
        return;
    };
    if let Some(mut mat) = materials.get_mut(&handle) {
        shift_red_to_orange(&mut mat);
        if let Some(tex) = &mat.base_color_texture
            && !pending.contains(tex)
        {
            pending.push(tex.clone());
        }
    }
    swaps.mats.push((target.1.clone(), handle.clone()));
    *target.1 = handle;
}

/// Blanks procedural sub-parts (`Trim`, `Dark`, `Glow`) that were not supplied when `Hull` came
/// from a `.glb` override.
fn blank_unmatched(
    meshes: &mut Assets<Mesh>,
    looks: &mut Looks,
    matched: &[bool; 5],
    swaps: &mut HandleSwaps,
) {
    let blank = meshes.add(Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    ));
    for skin in [Skin::Trim, Skin::Dark, Skin::Glow] {
        let i = skin as usize;
        if !matched[i] {
            swaps.meshes.push((looks.hull[i].clone(), blank.clone()));
            looks.hull[i] = blank.clone();
        }
    }
}

/// Swaps named skin parts (`Hull`, `Trim`, `Dark`, `Glass`, `Glow`) or falls back to the first
/// mesh as `Hull`, returning whether the primary hull was overridden.
pub(super) fn apply_skins(
    gltf: &Gltf,
    stores: &GltfStores,
    looks: &mut Looks,
    pending: &mut Vec<Handle<Image>>,
    (meshes, materials, swaps): (
        &mut Assets<Mesh>,
        &mut Assets<StandardMaterial>,
        &mut HandleSwaps,
    ),
) -> bool {
    let names = ["Hull", "Trim", "Dark", "Glass", "Glow"];
    let mut matched = [false; 5];
    for (skin, name) in Skin::ALL.into_iter().zip(names) {
        if let Some(part) = resolve_named_part(gltf, &stores.nodes, &stores.meshes, name) {
            let i = skin as usize;
            matched[i] = true;
            swap_part(
                part,
                (&mut looks.hull[i], &mut looks.skins[i]),
                (&stores.materials, materials, pending),
                swaps,
            );
        }
    }
    if !matched.iter().any(|&hit| hit)
        && let Some(part) = first_mesh(gltf, &stores.meshes)
    {
        matched[0] = true;
        swap_part(
            part,
            (&mut looks.hull[0], &mut looks.skins[0]),
            (&stores.materials, materials, pending),
            swaps,
        );
    }
    if matched[0] {
        blank_unmatched(meshes, looks, &matched, swaps);
    }
    matched[0]
}

/// Swaps `Far` and `Leg` when named, or aligns them to the overridden hull when absent.
fn apply_leg_and_far(
    gltf: &Gltf,
    stores: &GltfStores,
    looks: &mut Looks,
    pending: &mut Vec<Handle<Image>>,
    (meshes, materials, swaps, hull): (
        &mut Assets<Mesh>,
        &mut Assets<StandardMaterial>,
        &mut HandleSwaps,
        bool,
    ),
) {
    if let Some(part) = resolve_named_part(gltf, &stores.nodes, &stores.meshes, "Far") {
        swap_part(
            part,
            (&mut looks.far.0, &mut looks.far.1),
            (&stores.materials, materials, pending),
            swaps,
        );
    } else if hull {
        let next = (looks.hull[0].clone(), looks.skins[0].clone());
        swaps.meshes.push((looks.far.0.clone(), next.0.clone()));
        swaps.mats.push((looks.far.1.clone(), next.1.clone()));
        looks.far = next;
    }
    if let Some((mesh, _)) = resolve_named_part(gltf, &stores.nodes, &stores.meshes, "Leg") {
        swaps.meshes.push((looks.leg.clone(), mesh.clone()));
        looks.leg = mesh;
    } else if hull {
        let blank = meshes.add(Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        ));
        swaps.meshes.push((looks.leg.clone(), blank.clone()));
        looks.leg = blank;
    }
}

/// Looks up `name` in `gltf` and swaps it into `target` when present.
fn try_named(
    name: &str,
    gltf: &Gltf,
    stores: &GltfStores,
    target: (&mut Handle<Mesh>, &mut Handle<StandardMaterial>),
    (materials, pending, swaps): (
        &mut Assets<StandardMaterial>,
        &mut Vec<Handle<Image>>,
        &mut HandleSwaps,
    ),
) {
    if let Some(part) = resolve_named_part(gltf, &stores.nodes, &stores.meshes, name) {
        swap_part(part, target, (&stores.materials, materials, pending), swaps);
    }
}

/// Swaps optional `Far`, `Leg`, `Canopy`, `CanopyGlass` and `Cockpit` nodes into `looks`.
pub(super) fn apply_extras(
    gltf: &Gltf,
    stores: &GltfStores,
    looks: &mut Looks,
    pending: &mut Vec<Handle<Image>>,
    (meshes, materials, swaps, hull): (
        &mut Assets<Mesh>,
        &mut Assets<StandardMaterial>,
        &mut HandleSwaps,
        bool,
    ),
) {
    apply_leg_and_far(
        gltf,
        stores,
        looks,
        pending,
        (meshes, materials, swaps, hull),
    );
    let (glass, frame) = looks.cockpit.canopy.split_at_mut(1);
    for (name, slot) in [("Canopy", &mut frame[0]), ("CanopyGlass", &mut glass[0])] {
        let target = (&mut slot.0, &mut slot.1);
        try_named(name, gltf, stores, target, (materials, pending, swaps));
    }
    if let Some(first) = looks.cockpit.fixed.first_mut() {
        let target = (&mut first.0, &mut first.1);
        try_named("Cockpit", gltf, stores, target, (materials, pending, swaps));
    }
}
