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
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use super::lot::Lot;
use crate::world::Reading;

/// Where the hull shader is embedded.
const SHADER: &str = "embedded://abstractions/home/hull.wesl";

/// The material of the base: the standard material, its fragment stage drawing each finish.
pub type HullMaterial = ExtendedMaterial<StandardMaterial, Hull>;

/// What the hull shader adds to the standard material.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Hull {
    /// The linear colour of the dust in `xyz`, the bare ground of the planet at the base, and its strength
    /// in `w`, from 0 for none to 1.
    #[uniform(100)]
    pub dust: Vec4,
}

impl MaterialExtension for Hull {
    /// Points at the shader that draws the finishes.
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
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
        extension: Hull { dust },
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

/// Embeds the hull shader and registers the material of the base.
pub fn plugin(app: &mut App) {
    embedded_asset!(app, "hull.wesl");
    app.add_plugins(MaterialPlugin::<HullMaterial>::default());
}
