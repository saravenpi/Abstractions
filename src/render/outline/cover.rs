//! The cover of the outline: a copy of each mesh of the outlined thing that writes no colour and
//! the nearest depth over its whole footprint, so no rim drawn after it shows inside the thing.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, ColorWrites, CompareFunction, RenderPipelineDescriptor,
    SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// Sort distance in metres added to a cover: far past any real depth, so the covers draw after
/// every transparent thing of the world.
const COVER_LAST: f32 = 1.0e4;

/// The cover of one mesh of the outlined thing: it writes no colour, and over its whole footprint
/// the nearest depth there is, so no rim drawn after it shows there. Its depth is not tested: a
/// rim behind a wall in front of the thing is hidden by that wall anyway.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub struct CoverMaterial {}

impl Material for CoverMaterial {
    /// Points at the shader that pins every vertex to the near plane.
    fn vertex_shader() -> ShaderRef {
        "embedded://abstractions/render/outline/cover.wesl".into()
    }

    /// Points at the shader that writes nothing.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/render/outline/cover.wesl".into()
    }

    /// Drawn in the transparent pass, after the world it covers.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Sorted after every transparent thing of the world.
    fn depth_bias(&self) -> f32 {
        COVER_LAST
    }

    /// The cover stays out of the depth prepass.
    fn enable_prepass() -> bool {
        false
    }

    /// The cover casts no shadow.
    fn enable_shadows() -> bool {
        false
    }

    /// Writes depth and no colour, and skips the depth test.
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(true);
            depth.depth_compare = Some(CompareFunction::Always);
        }
        if let Ok(fragment) = descriptor.fragment_mut() {
            for target in fragment.targets.iter_mut().flatten() {
                target.write_mask = ColorWrites::empty();
            }
        }
        Ok(())
    }
}
