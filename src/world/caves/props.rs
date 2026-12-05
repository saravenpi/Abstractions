//! The shared cave materials: the rock of the shell, the glow of the flora, and one lit material per
//! mineral for the crystal clusters and ore lumps of [`super::node`], in the colours of
//! [`Mineral::linear`]. A crystal glows and an ore barely shows, and both keep their facets.

use bevy::asset::uuid_handle;
use bevy::prelude::*;

use super::ActiveCaves;
use super::plan::CavePlan;
use crate::world::Globe;
use crate::world::mesh::Frame;
use crate::world::rocks::{Mineral, mined_vein};

/// Share of its tone the brightest face of a crystal gives off. It stays under 1: the glow is added
/// to the light the crystal catches, and a glow over its tone drowns that light and the hue with it.
/// Unit: none.
pub const CRYSTAL_GLOW: f32 = 0.6;

/// Share of its tone the brightest face of an ore lump gives off: enough for a lump in the dark end of
/// an alcove to show the colour of its mineral, and too little to read as a glow. Unit: none.
pub const ORE_LIFT: f32 = 0.1;

/// The grey ramp of [`super::node::ramp`], which scales the glow of each face of a node.
pub const RAMP: Handle<Image> = uuid_handle!("7a3d9c14-5e2b-4f86-b1d0-93c6e8a2f7b5");

/// Returns true when `mineral` grows in clear crystals that glow in the dark of a cave, false for an
/// ore or a rock that sits in dull lumps.
pub fn crystal(mineral: Mineral) -> bool {
    matches!(
        mineral,
        Mineral::Quartz
            | Mineral::Amethyst
            | Mineral::Cryolite
            | Mineral::Corundum
            | Mineral::Moissanite
            | Mineral::Lonsdaleite
            | Mineral::Cinnabar
            | Mineral::Brimstone
    )
}

/// Returns the shared rock material of the cave shells, made once.
pub(super) fn shell_material(
    active: &mut ActiveCaves,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    let made = active.shell_mat.get_or_insert_with(|| {
        materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.92,
            ..default()
        })
    });
    made.clone()
}

/// Returns the look of a node of `mineral`: lit, in the colours of its mesh, a crystal smooth and
/// gleaming, an ore dull. Its glow is its tone times [`CRYSTAL_GLOW`] or [`ORE_LIFT`], scaled face by
/// face by the grey ramp, so the glow adds to the shading and never replaces it.
pub fn node_look(mineral: Mineral) -> StandardMaterial {
    let (glow, perceptual_roughness, reflectance) = if crystal(mineral) {
        (CRYSTAL_GLOW, 0.2, 0.7)
    } else {
        (ORE_LIFT, 0.7, 0.4)
    };
    let [r, g, b] = mineral.linear().map(|c| c * glow);
    StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::rgb(r, g, b),
        emissive_texture: Some(RAMP),
        perceptual_roughness,
        reflectance,
        ..default()
    }
}

/// Returns the material of a node of `mineral`, made once per mineral.
pub(crate) fn node_material(
    active: &mut ActiveCaves,
    materials: &mut Assets<StandardMaterial>,
    mineral: Mineral,
) -> Handle<StandardMaterial> {
    let made = active.nodes.entry(mineral);
    made.or_insert_with(|| materials.add(node_look(mineral)))
        .clone()
}

/// Returns the material of cave flora glowing `emissive` on its brightest face, scaled face by face by
/// the grey ramp as a node is, so a glowing spire keeps its facets: two-sided, so a leaf shows from both
/// faces. Every one shares one pipeline, which the warm-up compiles.
pub fn glow_material(emissive: LinearRgba) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        emissive,
        emissive_texture: Some(RAMP),
        perceptual_roughness: 0.45,
        cull_mode: None,
        ..default()
    }
}

/// Samples the planet's deep underground vein at the cavern chamber for the accent colour of crystal
/// flora, in sRGB.
pub fn cave_accent(globe: &Globe, frame: &Frame, plan: &CavePlan) -> [f32; 3] {
    let world = frame.origin + frame.rot * plan.chamber_center.as_dvec3();
    mined_vein(globe.record(), globe.seed(), world, 6.5)
        .unwrap_or(Mineral::Amethyst)
        .srgb()
}
