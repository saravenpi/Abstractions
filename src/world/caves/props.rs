//! The shared cave materials and meshes: the glow of the flora, one lit material per mineral for the
//! crystal clusters and ore lumps of [`super::node`], in the colours of [`Mineral::linear`] under the
//! surface of their stone, and one mesh per shape of a node. A crystal glows and an ore barely shows, and
//! both keep their facets.

use bevy::asset::uuid_handle;
use bevy::prelude::*;

use super::ActiveCaves;
use super::node::node_mesh;
use super::plan::CavePlan;
use super::tune::GLOW_NITS;
use crate::world::Globe;
use crate::world::ground::{Facets, NodeMaterial};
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

/// Returns the look of a node of `mineral`: lit, in the colours of its mesh, with the finish of its
/// mineral, which the stone surface lays face by face. Its glow is its tone times [`CRYSTAL_GLOW`] or
/// [`ORE_LIFT`], scaled face by face by the grey ramp, so the glow adds to the shading and never replaces
/// it.
pub fn node_look(mineral: Mineral) -> NodeMaterial {
    let glow = if crystal(mineral) {
        CRYSTAL_GLOW
    } else {
        ORE_LIFT
    };
    let [r, g, b] = mineral.linear().map(|c| c * glow);
    let look = mineral.look();
    let base = StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::rgb(r, g, b),
        emissive_texture: Some(RAMP),
        metallic: look.metallic,
        perceptual_roughness: look.roughness,
        reflectance: look.reflectance(),
        ..default()
    };
    NodeMaterial {
        base,
        extension: Facets::default(),
    }
}

/// Returns the material of a node of `mineral`, made once per mineral.
pub(crate) fn node_material(
    active: &mut ActiveCaves,
    materials: &mut Assets<NodeMaterial>,
    mineral: Mineral,
) -> Handle<NodeMaterial> {
    let made = active.nodes.entry(mineral);
    made.or_insert_with(|| materials.add(node_look(mineral)))
        .clone()
}

/// Returns the mesh of variant `variant` of the node of `mineral`, whole or broken, added once and shared
/// by every node that shows it.
pub(crate) fn node_shape(
    active: &mut ActiveCaves,
    meshes: &mut Assets<Mesh>,
    (mineral, variant, whole): (Mineral, usize, bool),
) -> Handle<Mesh> {
    let made = active.shapes.entry((mineral, variant, whole));
    made.or_insert_with(|| meshes.add(node_mesh(mineral, variant, whole)))
        .clone()
}

/// Returns the material of cave flora glowing `emissive` on its brightest face, its colour times
/// [`GLOW_NITS`] candela per square metre seen through the camera exposure, scaled face by face by the
/// grey ramp as a node is, so a glowing spire keeps its facets and a cap its shading: two-sided, so a
/// leaf shows from both faces. Every one shares one pipeline, which the warm-up compiles.
pub fn glow_material(emissive: LinearRgba) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        emissive: emissive * GLOW_NITS,
        emissive_exposure_weight: 1.0,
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
