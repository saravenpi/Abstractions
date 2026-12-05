//! The material of the crack: the uniform `crack.wesl` reads, blended over what lies under it.

use bevy::pbr::Material;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// Uniform block read by `crack.wesl`. Every field is a `vec4` so the layout never needs padding.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct CrackUniform {
    /// Middle of the crack in render space in xyz, half its side in metres in w.
    pub centre: Vec4,
    /// Unit axis across the crack in xyz.
    pub across: Vec4,
    /// Unit axis up the crack in xyz.
    pub up: Vec4,
    /// Share of the crack grown in x (0 to 1), its seed in y.
    pub grown: Vec4,
    /// Linear RGB of the crack in xyz, its opacity in w.
    pub ink: Vec4,
}

/// Material of the crack.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub struct CrackMaterial {
    /// Values for the shader.
    #[uniform(0)]
    pub crack: CrackUniform,
}

impl Material for CrackMaterial {
    /// Points at the shader embedded in the binary.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/craft/pack/pick/crack/crack.wesl".into()
    }

    /// The crack darkens what lies under it.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// The crack stays out of the depth prepass.
    fn enable_prepass() -> bool {
        false
    }

    /// The crack casts no shadow.
    fn enable_shadows() -> bool {
        false
    }
}
