//! The material of the leaves of near plants: the ground material with a vertex stage that sways every leaf
//! card in the wind the blades of grass bend in.
//!
//! The ground material has no vertex stage of its own, and one added to it would run for the terrain, the
//! props and the buildings too. So the leaves have their own material type: the same standard material, the
//! same light, turf and season as the ground, read by the same fragment shader, and the wind texture of the
//! blades after them. The wood of a near plant keeps the ground material and stands still, so a trunk never
//! leaves its collider.
//!
//! The leaves stay out of the depth and normal prepasses, so their main pass must not read either: Bevy has
//! every forward pipeline load its normal from the normal prepass, and its ambient occlusion from the pass
//! built on the prepasses, when the camera has them. A leaf would then be lit by the normal and occluded by
//! the ground or the sky behind it, and show that scene through itself in odd colours. See [`own_shading`].

use bevy::asset::embedded_asset;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::{ShaderDefVal, ShaderRef};

use crate::world::blades::TurfUniform;

/// The material of the leaves of near plants: the standard lit material, its vertex shader swaying them.
pub type LeafMaterial = ExtendedMaterial<StandardMaterial, Swaying>;

/// What the leaf shaders add to the standard material: what the ground adds, and the wind.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Swaying {
    /// The light of the planet under the camera, shared with the ground material.
    #[texture(100, filterable = false)]
    pub place: Handle<Image>,
    /// The look of the turf, which the fragment shader of the ground reads; leaves carry none.
    #[uniform(101)]
    pub turf: TurfUniform,
    /// The season of the planet under the camera, shared with the ground material.
    #[texture(102, filterable = false)]
    pub season: Handle<Image>,
    /// The wind in one texel, shared with the blades of grass: its velocity in metres per second in render
    /// axes, and its gust strength.
    #[texture(103, filterable = false)]
    pub wind: Handle<Image>,
}

impl MaterialExtension for Swaying {
    /// Points at the shader that moves each corner of a leaf with the wind.
    fn vertex_shader() -> ShaderRef {
        "embedded://abstractions/world/propmesh/cover/leaf.wesl".into()
    }

    /// Points at the shader of the ground, so leaves are lit as the ground is.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/world/ground.wesl".into()
    }

    /// The leaves stay out of the depth prepass, whose vertex shader would not sway them.
    fn enable_prepass() -> bool {
        false
    }

    /// Lights every leaf by its own normal and leaves it unoccluded by the scene behind it: see
    /// [`own_shading`].
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        own_shading(descriptor);
        Ok(())
    }
}

/// The shader defs with which Bevy has a forward fragment stage read the prepasses at its pixel: its normal,
/// and the ambient occlusion computed from the depth and normals there.
const PREPASS_READS: [&str; 2] = ["LOAD_PREPASS_NORMALS", "SCREEN_SPACE_AMBIENT_OCCLUSION"];

/// Takes the [`PREPASS_READS`] off the fragment stage of `descriptor`, so a mesh absent from the prepasses
/// takes its normal from its own vertices and normal map, and no occlusion from what lies behind it.
pub(super) fn own_shading(descriptor: &mut RenderPipelineDescriptor) {
    if let Some(fragment) = descriptor.fragment.as_mut() {
        let read = PREPASS_READS.map(ShaderDefVal::from);
        fragment.shader_defs.retain(|def| !read.contains(def));
    }
}

/// Embeds the leaf shader and registers the leaf material and its warm-up.
pub fn plugin(app: &mut App) {
    embedded_asset!(app, "leaf.wesl");
    app.add_plugins(MaterialPlugin::<LeafMaterial>::default());
    crate::render::warm_material::<LeafMaterial>(app);
}
