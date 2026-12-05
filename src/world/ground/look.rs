//! How the ground material draws: its own vertex stage, which hands the fragment stage what a terrain mesh
//! carries beyond the standard attributes, and the switch that lays the ground materials only on the meshes
//! that carry their shares.
//!
//! Terrain, props, grass and buildings share the material. Only a terrain mesh carries
//! [`ATTRIBUTE_STRATA`], and its pipeline alone gets the shader def `GROUND_STRATA`, which turns the ground
//! materials on; a mesh that carries [`ATTRIBUTE_SHELTER`] gets `GROUND_SHELTER`, which gives a pit the light
//! of its own walls. Every other mesh draws as before.

use bevy::asset::embedded_asset;
use bevy::mesh::{
    MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexAttributeDescriptor, VertexFormat,
};
use bevy::pbr::{MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline};
use bevy::prelude::*;
use bevy::render::render_resource::{RenderPipelineDescriptor, SpecializedMeshPipelineError};
use bevy::shader::{Shader, ShaderRef, load_shader_library};

use super::Daylit;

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

/// Location of the strata in the vertex stage, after the standard attributes: `ground/vertex.wesl`.
const STRATA_AT: u32 = 8;

/// Location of the share of sky in the vertex stage.
const SHELTER_AT: u32 = 9;

impl MaterialExtension for Daylit {
    /// Points at the vertex stage of the ground, the standard one that also hands on the strata.
    fn vertex_shader() -> ShaderRef {
        "embedded://abstractions/world/ground/vertex.wesl".into()
    }

    /// Points at the fragment shader embedded in the binary. The depth and shadow passes keep
    /// the shaders of the standard material.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/world/ground.wesl".into()
    }

    /// Feeds the strata and the share of sky of a mesh that carries them to the vertex stage, and turns on
    /// the shading that reads them. The depth and shadow passes get the attributes too and read nothing.
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let strata = ATTRIBUTE_STRATA.at_shader_location(STRATA_AT);
        carry(descriptor, layout, strata, "GROUND_STRATA")?;
        let shelter = ATTRIBUTE_SHELTER.at_shader_location(SHELTER_AT);
        carry(descriptor, layout, shelter, "GROUND_SHELTER")
    }
}

/// Adds `attribute` to the vertex buffer of `descriptor` and the shader def `def` to both stages when the
/// mesh of `layout` carries it, and leaves the pipeline as it is when not.
fn carry(
    descriptor: &mut RenderPipelineDescriptor,
    layout: &MeshVertexBufferLayoutRef,
    attribute: VertexAttributeDescriptor,
    def: &'static str,
) -> Result<(), SpecializedMeshPipelineError> {
    if !layout.0.contains(attribute.id) {
        return Ok(());
    }
    let found = layout.0.get_layout(&[attribute])?;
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

/// Embeds the vertex stage and the shader modules of the ground materials.
pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "vertex.wesl");
    if app.world().contains_resource::<Assets<Shader>>() {
        load_shader_library!(app, "io.wesl");
        load_shader_library!(app, "layers.wesl");
        load_shader_library!(app, "shelter.wesl");
    }
}
