//! The material of the base: the standard lit material with a fragment stage (`hull.wesl`) that draws the
//! surface of each finish from what its triangles carry, with no texture: the seams and tones of the
//! cladding, the tread of the floor plates, the cells of the solar panels, worn chamfers and the dust of the
//! ground. One material draws the shell, the rooms and the door leaf, so the whole base is three draws.
//!
//! The vertex stage stays the standard one, so the base casts shadows, writes depth and fills the
//! prepasses as any mesh.

use bevy::asset::embedded_asset;
use bevy::material::OpaqueRendererMethod;
use bevy::math::DVec3;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

#[path = "textures.rs"]
mod textures;

#[cfg(test)]
#[path = "tests_textures.rs"]
mod tests_textures;

use super::lot::Lot;
use crate::world::Reading;

/// Where the hull shader is embedded.
const SHADER: &str = "embedded://abstractions/home/hull.wesl";

/// The material of the base: the standard material, its fragment stage drawing each finish.
pub type HullMaterial = ExtendedMaterial<StandardMaterial, Hull>;

/// Mean linear colour, repeat size and active flag passed to the hull shader for textured finishes.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct HullLayers {
    /// Mean linear colour in `xyz` and repeat size in metres in `w` for Clad, Metal, Grate, Deck.
    pub means: [Vec4; 4],
    /// Active flag: `x > 0.5` once the texture arrays are bound, `0.0` in procedural mode.
    pub live: Vec4,
}

/// Pipeline specialization key for [`Hull`], enabling `HOME_TEXTURES` only when textures are bound.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct HullKey {
    /// True when both texture arrays are bound and active.
    pub textured: bool,
}

impl From<&Hull> for HullKey {
    /// Derives the specialization key from whether `hull` carries active texture arrays.
    fn from(hull: &Hull) -> Self {
        Self {
            textured: hull.albedo.is_some() && hull.pack.is_some() && hull.layers.live.x > 0.5,
        }
    }
}

/// What the hull shader adds to the standard material.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
#[bind_group_data(HullKey)]
pub struct Hull {
    /// The linear colour of the dust in `xyz`, the bare ground of the planet at the base, and its strength
    /// in `w`, from 0 for none to 1.
    #[uniform(100)]
    pub dust: Vec4,
    /// PBR albedo array for Clad (0), Metal (1), Grate (2), Deck (3), in sRGB.
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    pub albedo: Option<Handle<Image>>,
    /// PBR pack array (tangent normal RG, roughness B, height/AO A), linear.
    #[texture(103, dimension = "2d_array")]
    pub pack: Option<Handle<Image>>,
    /// Mean linear colour, repeat size and active flag for each textured layer.
    #[uniform(104)]
    pub layers: HullLayers,
}

impl MaterialExtension for Hull {
    /// Points at the shader that draws the finishes.
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    /// Enables `HOME_TEXTURES` on the fragment stage when texture arrays are bound.
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.textured
            && let Some(fragment) = descriptor.fragment.as_mut()
        {
            fragment.shader_defs.push("HOME_TEXTURES".into());
        }
        Ok(())
    }
}

/// Returns the material of the base, dusted with the linear colour and strength `dust`. The roughness and
/// the metalness of each finish come from the shader; the base material is white, so the vertex colours
/// are the paint.
pub fn hull(dust: Vec4) -> HullMaterial {
    ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.5,
            metallic: 0.0,
            reflectance: 0.5,
            opaque_render_method: OpaqueRendererMethod::Forward,
            ..default()
        },
        extension: Hull { dust, ..default() },
    }
}

/// Returns the dust of the base on `lot`: the linear colour of the bare ground the meshes of the world draw
/// at its centre, under its ground cover, at full strength.
pub fn dust(lot: &Lot) -> Vec4 {
    let globe = lot.view().globe();
    let dir = lot.planet(Vec3::ZERO).normalize_or(DVec3::Y);
    let (height, spot) = globe.glance(dir);
    let shown = globe.locale_colour(Reading::glanced(height, &spot), &globe.locale(dir));
    let linear = LinearRgba::from(Srgba::rgb(shown.x, shown.y, shown.z));
    Vec4::new(linear.red, linear.green, linear.blue, 1.0)
}

/// Embeds the hull shader and registers the material of the base and its optional textures.
pub fn plugin(app: &mut App) {
    embedded_asset!(app, "hull.wesl");
    app.add_plugins(MaterialPlugin::<HullMaterial>::default());
    textures::plugin(app);
}
