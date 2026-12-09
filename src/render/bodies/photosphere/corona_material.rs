//! The material of the corona: the light of the star, added to the sky around its disc. It holds the
//! colour and the luminance of the disc, and the reach and the share of its glow, and it draws the
//! quad that `corona.wesl` turns to the camera.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::corona_shape::reach;
use super::still;
use crate::render::bodies::tune::CORONA_SHARE;
use crate::universe::StarSpec;

/// Path of the shader the corona is drawn with, embedded in the binary.
const SHADER: &str = "embedded://abstractions/render/bodies/photosphere/corona.wesl";

/// Uniform block read by `corona.wesl`. Every field is a `vec4` so the layout never needs padding.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct CoronaUniform {
    /// Linear colour of the light of the star in xyz and the luminance of the centre of its disc in
    /// w, as the disc has them.
    pub disc: Vec4,
    /// Radius of the glow in radii of the disc in x, the share of the luminance of the disc centre
    /// that the glow gives at its rim in y, and the strength of the corona from 0 to 1 in z, which
    /// `place` sets each frame from the apparent size of the disc.
    pub shape: Vec4,
}

/// Material of the corona: the light of the star, added to the sky around its disc.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default, PartialEq)]
pub struct CoronaMaterial {
    /// Values for the shader.
    #[uniform(0)]
    pub corona: CoronaUniform,
}

impl CoronaMaterial {
    /// Returns the corona of `star`, lit with the colour and the luminance its disc is drawn with.
    pub fn of(star: &StarSpec) -> Self {
        let disc = still(star).color;
        Self {
            corona: CoronaUniform {
                disc,
                shape: Vec4::new(reach(disc.w), CORONA_SHARE, 0.0, 0.0),
            },
        }
    }
}

impl Material for CoronaMaterial {
    /// Points at the shader embedded in the binary, which faces the quad to the camera.
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    /// Points at the shader embedded in the binary, which draws the glow past the rim.
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    /// Light adds to the sky behind it.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    /// The corona stays out of the depth prepass, like the disc.
    fn enable_prepass() -> bool {
        false
    }

    /// Draws both faces, and writes no depth, so the bodies drawn after it stay visible.
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        if let Some(depth) = descriptor.depth_stencil.as_mut() {
            depth.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}
