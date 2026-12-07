//! Analytical additive material for comet comas and tails.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// Uniform values read by `comet.wesl`.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct CometUniform {
    /// Linear glow colour in xyz and capped scalar brightness in w.
    pub color: Vec4,
    /// Silhouette falloff exponent in x and coma flag (> 0.5 for coma) in y.
    pub shape: Vec4,
}

impl CometUniform {
    /// Returns the uniform values of a soft comet coma in `tint` at `strength`.
    pub fn coma(tint: Vec3, strength: f32) -> Self {
        Self {
            color: tint.extend(strength),
            shape: Vec4::new(2.5, 1.0, 0.0, 0.0),
        }
    }

    /// Returns the uniform values of a comet tail in `tint` at `strength`.
    pub fn tail(tint: Vec3, strength: f32) -> Self {
        Self {
            color: tint.extend(strength),
            shape: Vec4::new(2.5, 0.0, 0.0, 0.0),
        }
    }
}

/// Additive soft-edge material for a comet coma or tail.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub struct CometMaterial {
    /// Values read by the shader.
    #[uniform(0)]
    pub glow: CometUniform,
}

impl Material for CometMaterial {
    /// Points at the embedded comet shader.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/render/belt/comet.wesl".into()
    }

    /// Adds comet light over what lies behind without clipping into sharp geometry.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    /// Leaves translucent comet glow out of the depth prepass.
    fn enable_prepass() -> bool {
        false
    }

    /// Disables depth writes so overlapping coma and tails never mask each other.
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}
