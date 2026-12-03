//! The rims of the outline: inverted hulls in one flat colour, the faint dark halo and the light
//! line over it. Both draw after the covers, the line last.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

/// Linear brightness of the line: near white once tonemapped, under the bloom threshold.
const GLOW: f32 = 1.2;

/// Share of the opacity of the line that the dark halo takes: enough to part the line from snow
/// or a bright sky, faint enough not to read as a border.
pub const SHADE: f32 = 0.4;

/// Sort distance in metres added to a halo: after the covers.
const HALO_LAST: f32 = 2.0e4;

/// Sort distance in metres added to a line: after the halos, so the line lies over them.
const LINE_LAST: f32 = 3.0e4;

/// A rim: an inverted hull drawn in one flat colour, unlit and without fog.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct RimMaterial {
    /// Linear colour and opacity of the rim.
    #[uniform(0)]
    pub color: LinearRgba,
    /// Sort distance in metres added to the rim, which sets when it draws.
    pub order: f32,
}

impl RimMaterial {
    /// Returns the light line at opacity `alpha`.
    pub fn line(alpha: f32) -> Self {
        Self {
            color: LinearRgba::new(GLOW, GLOW, GLOW, alpha),
            order: LINE_LAST,
        }
    }

    /// Returns the dark halo around a line of opacity `alpha`.
    pub fn halo(alpha: f32) -> Self {
        Self {
            color: LinearRgba::new(0.0, 0.0, 0.0, alpha * SHADE),
            order: HALO_LAST,
        }
    }
}

impl Material for RimMaterial {
    /// Points at the shader that draws the flat colour.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/render/outline/rim.wesl".into()
    }

    /// The rim is blended over what lies behind it.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Sorted after the covers, the line after the halo.
    fn depth_bias(&self) -> f32 {
        self.order
    }

    /// The rim stays out of the depth prepass.
    fn enable_prepass() -> bool {
        false
    }

    /// The rim casts no shadow.
    fn enable_shadows() -> bool {
        false
    }

    /// Draws the hull inside out: only its back faces, which show past the silhouette.
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = Some(Face::Front);
        Ok(())
    }
}
