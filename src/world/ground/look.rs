//! How the ground material draws: its own vertex stage, which hands the fragment stage what a terrain mesh
//! carries beyond the standard attributes, and the switch that lays the ground materials only on the meshes
//! that carry their shares.
//!
//! Terrain, props, grass and buildings share the material. Only a terrain mesh carries
//! [`ATTRIBUTE_STRATA`], and its pipeline alone gets the shader def `GROUND_STRATA`, which turns the ground
//! materials on; a mesh that carries [`ATTRIBUTE_SHELTER`] gets `GROUND_SHELTER`, which gives a pit the light
//! of its own walls; a stone mesh that carries [`super::ATTRIBUTE_STONE`] gets `GROUND_STONE`, which lays the
//! surface of its mineral. Every other mesh draws as before.
//!
//! A terrain mesh that morphs to the shape of its parent carries that shape in plain vertex attributes,
//! [`ATTRIBUTE_PARENT_POSITION`], [`ATTRIBUTE_PARENT_NORMAL`] and [`ATTRIBUTE_PARENT_COLOUR`], and gets
//! `GROUND_PARENT`. Its vertex stage, in the main pass and in the prepass the depth, normal and shadow
//! passes share, mixes its own shape with its parent's by the factor its `MeshTag` holds, with the same
//! arithmetic in both, so the passes put every vertex at the same depth. No terrain mesh has a Bevy morph
//! target: they all lived in one storage buffer that grew with the terrain until it passed the binding
//! limit of the device.

use bevy::asset::embedded_asset;
use bevy::mesh::{
    MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexAttributeDescriptor, VertexFormat,
};
use bevy::pbr::{MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline};
use bevy::prelude::*;
use bevy::render::render_resource::{RenderPipelineDescriptor, SpecializedMeshPipelineError};
use bevy::shader::{Shader, ShaderRef, load_shader_library};

use super::Daylit;
use super::stone::carry_stone;

/// Shares of ground material at a vertex of a terrain mesh, from [`crate::world::lands::Lands::shares`]: bare
/// rock, scree, lasting snow less the share the sea soaks, and sand. What they leave is open ground.
pub const ATTRIBUTE_STRATA: MeshVertexAttribute = MeshVertexAttribute::new(
    "Ground_Strata",
    0x6772_6f75_6e64_0001,
    VertexFormat::Float32x4,
);

/// Share of the sky a vertex of a terrain mesh sees, from 0 to 1, from [`super::shelter::crater_sky`]: 1 on open
/// ground, less in a pit or a cut.
pub const ATTRIBUTE_SHELTER: MeshVertexAttribute = MeshVertexAttribute::new(
    "Ground_Shelter",
    0x6772_6f75_6e64_0002,
    VertexFormat::Float32,
);

/// Where the parent of a node draws a vertex of its mesh, in the frame of the mesh: the position the
/// vertex takes at morph factor 1.
pub const ATTRIBUTE_PARENT_POSITION: MeshVertexAttribute = MeshVertexAttribute::new(
    "Ground_Parent_Position",
    0x6772_6f75_6e64_0003,
    VertexFormat::Float32x3,
);

/// The normal the parent gives a vertex, in the frame of the mesh, not always of unit length: the normal
/// at morph factor 1.
pub const ATTRIBUTE_PARENT_NORMAL: MeshVertexAttribute = MeshVertexAttribute::new(
    "Ground_Parent_Normal",
    0x6772_6f75_6e64_0004,
    VertexFormat::Float32x3,
);

/// The colour the parent gives a vertex, laid out as the vertex colour of a terrain mesh: the colour at
/// morph factor 1.
pub const ATTRIBUTE_PARENT_COLOUR: MeshVertexAttribute = MeshVertexAttribute::new(
    "Ground_Parent_Colour",
    0x6772_6f75_6e64_0005,
    VertexFormat::Float32x4,
);

/// Location of the strata in the vertex stage, after the standard attributes: `ground/vertex.wesl`.
const STRATA_AT: u32 = 8;

/// Location of the share of sky in the vertex stage.
const SHELTER_AT: u32 = 9;

/// Location of the parent position in both vertex stages; the parent normal and colour follow it.
const PARENT_AT: u32 = 10;

impl MaterialExtension for Daylit {
    /// Points at the vertex stage of the ground, the standard one that also hands on the strata.
    fn vertex_shader() -> ShaderRef {
        "embedded://abstractions/world/ground/vertex.wesl".into()
    }

    /// Points at the fragment shader embedded in the binary. The depth and shadow passes keep
    /// the fragment shaders of the standard material.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/world/ground.wesl".into()
    }

    /// Points at the vertex stage of the prepass, which the depth, normal and shadow passes share: the
    /// standard one that also moves a morphing mesh toward the shape of its parent.
    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://abstractions/world/ground/prepass.wesl".into()
    }

    /// Feeds the strata, the share of sky and the shape of the parent of a mesh that carries them to the
    /// vertex stage, and turns on the shading that reads them. The key does not matter: every pass, main,
    /// prepass or shadow, gets the same attributes at the same locations, so the layout of a mesh is the
    /// same in all. The prepass reads only the parent shape and leaves the rest.
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let strata = ATTRIBUTE_STRATA.at_shader_location(STRATA_AT);
        carry(descriptor, layout, &[strata], "GROUND_STRATA")?;
        let shelter = ATTRIBUTE_SHELTER.at_shader_location(SHELTER_AT);
        carry(descriptor, layout, &[shelter], "GROUND_SHELTER")?;
        let parent = [
            ATTRIBUTE_PARENT_POSITION.at_shader_location(PARENT_AT),
            ATTRIBUTE_PARENT_NORMAL.at_shader_location(PARENT_AT + 1),
            ATTRIBUTE_PARENT_COLOUR.at_shader_location(PARENT_AT + 2),
        ];
        carry(descriptor, layout, &parent, "GROUND_PARENT")?;
        carry_stone(descriptor, layout)
    }
}

/// Adds `attributes` to the vertex buffer of `descriptor` and the shader def `def` to both stages when the
/// mesh of `layout` carries them all, and leaves the pipeline as it is when not.
pub(super) fn carry(
    descriptor: &mut RenderPipelineDescriptor,
    layout: &MeshVertexBufferLayoutRef,
    attributes: &[VertexAttributeDescriptor],
    def: &'static str,
) -> Result<(), SpecializedMeshPipelineError> {
    if !attributes.iter().all(|a| layout.0.contains(a.id)) {
        return Ok(());
    }
    let found = layout.0.get_layout(attributes)?;
    let Some(buffer) = descriptor.vertex.buffers.first_mut() else {
        return Ok(());
    };
    buffer.attributes.extend(found.attributes);
    descriptor.vertex.shader_defs.push(def.into());
    if let Some(fragment) = descriptor.fragment.as_mut() {
        fragment.shader_defs.push(def.into());
    }
    Ok(())
}

/// Embeds the vertex stages and the shader modules of the ground materials.
pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "vertex.wesl");
    embedded_asset!(app, "prepass.wesl");
    embedded_asset!(app, "node.wesl");
    if app.world().contains_resource::<Assets<Shader>>() {
        load_shader_library!(app, "io.wesl");
        load_shader_library!(app, "parent.wesl");
        load_shader_library!(app, "layers.wesl");
        load_shader_library!(app, "stone.wesl");
    }
}
