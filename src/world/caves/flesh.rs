//! The material of the living flora of a cave, its giant fungi and its hanging roots: the standard lit
//! material, smooth and two-sided, its glow scaled part by part by the patterns of `flesh.wesl`, and its
//! hanging strands swaying in the draught. Like the leaves of near plants, see
//! `world/propmesh/cover/sway.rs`, it stays out of the prepasses, whose vertex stage would not sway it.

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::tune::{GLOW_NITS, GRAIN};
use crate::render::{Warm, own_shading};

/// The material of the living flora of a cave.
pub type FleshMaterial = ExtendedMaterial<StandardMaterial, Flesh>;

/// What the flesh shaders add to the standard material: the grain of their patterns and sway.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Flesh {
    /// Speckles per metre on a cap, lamellae per turn under a cap, fibres per turn round a stem or a
    /// root, and metres the tip of a strand of full swing moves, see [`GRAIN`].
    #[uniform(100)]
    pub grain: Vec4,
}

impl MaterialExtension for Flesh {
    /// Points at the shader that sways the hanging flora.
    fn vertex_shader() -> ShaderRef {
        "embedded://abstractions/world/caves/flesh.wesl".into()
    }

    /// Points at the shader that paints each part and masks its glow.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/world/caves/flesh.wesl".into()
    }

    /// The flora stays out of the depth prepass, whose vertex shader would not sway it.
    fn enable_prepass() -> bool {
        false
    }

    /// Lights the flora by its own normal, unoccluded by the scene behind it: see [`own_shading`].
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

/// Returns the material of living flora glowing `emissive` where it glows most, its colour times
/// [`GLOW_NITS`] candela per square metre seen through the camera exposure.
pub fn flesh(emissive: LinearRgba) -> FleshMaterial {
    let base = StandardMaterial {
        base_color: Color::WHITE,
        emissive: emissive * GLOW_NITS,
        emissive_exposure_weight: 1.0,
        perceptual_roughness: 0.6,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    ExtendedMaterial {
        base,
        extension: Flesh {
            grain: Vec4::from_array(GRAIN),
        },
    }
}

/// Returns one tiny triangle with the vertex layout of the living flora, for the pipeline warm-up.
pub fn speck() -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0, 1.0, 1.0, 0.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0, 0.0]; 3])
    .with_inserted_indices(Indices::U32(vec![0, 1, 2]))
}

/// Hands the flesh material and the vertex layout of the living flora to the pipeline warm-up.
fn warm(
    mut warm: ResMut<Warm>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FleshMaterial>>,
) {
    let material = materials.add(flesh(LinearRgba::WHITE));
    warm.add(meshes.add(speck()), material);
}

/// Embeds the flesh shader and registers the flesh material and its warm-up.
pub fn plugin(app: &mut App) {
    embedded_asset!(app, "flesh.wesl");
    app.add_plugins(MaterialPlugin::<FleshMaterial>::default());
    let warmed = warm
        .run_if(resource_exists::<Warm>)
        .run_if(resource_exists::<Assets<Mesh>>)
        .run_if(resource_exists::<Assets<FleshMaterial>>);
    app.add_systems(Startup, warmed);
    crate::render::warm_material::<FleshMaterial>(app);
}
