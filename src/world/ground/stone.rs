//! The surface of stones: the two vertex attributes a stone mesh carries, the table of the minerals the
//! shader `ground/stone.wesl` reads, and the material of the mineral nodes, which draws that surface under
//! the glow of a node.
//!
//! The rocks of the land are merged into the props of their chunk and drawn with the ground material; a
//! mesh that carries [`ATTRIBUTE_STONE`] gets the shader def `GROUND_STONE` there, which turns the surface
//! on. A mineral node of a cave or of dug ground is drawn with [`NodeMaterial`], the standard material of
//! its glow with the same surface on top.

use bevy::mesh::{
    MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexAttributeValues, VertexFormat,
};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::look::carry;
use crate::world::rocks::Mineral;

/// The mark of a corner of a stone: the number of its mineral in [`Mineral::ALL`] plus one, 0 on a mesh
/// that is no stone; 255 on a face of the mineral itself and 0 on its host rock; how far the face turns to
/// the sky, 0 to 255; and 0.
pub const ATTRIBUTE_STONE: MeshVertexAttribute = MeshVertexAttribute::new(
    "Ground_Stone",
    0x6772_6f75_6e64_0006,
    VertexFormat::Unorm8x4,
);

/// Where the shader reads the pattern of a stone at a corner, in metres in the frame of the stone: it
/// holds still on the stone however the render origin moves.
pub const ATTRIBUTE_STONE_AT: MeshVertexAttribute = MeshVertexAttribute::new(
    "Ground_Stone_At",
    0x6772_6f75_6e64_0007,
    VertexFormat::Float32x3,
);

/// Returns `mesh` with the marks `stone` and the places `at` of a stone, or as it is when no corner is marked.
pub fn stoned(mesh: Mesh, stone: Vec<[u8; 4]>, at: Vec<[f32; 3]>) -> Mesh {
    if stone.iter().all(|mark| mark[0] == 0) {
        return mesh;
    }
    mesh.with_inserted_attribute(ATTRIBUTE_STONE, VertexAttributeValues::Unorm8x4(stone))
        .with_inserted_attribute(ATTRIBUTE_STONE_AT, at)
}

/// Location of the place of the pattern in the vertex stage, after the parent shape: `ground/vertex.wesl`.
const STONE_AT_AT: u32 = 13;

/// Location of the mark in the vertex stage.
const STONE_AT: u32 = 14;

/// The minerals as `ground/stone.wesl` reads them: the `Stones` block, one row per mineral in the order of
/// [`Mineral::ALL`].
#[derive(Clone, Copy, Debug, PartialEq, ShaderType)]
pub struct StonesUniform {
    /// Linear colour of each mineral, and the number of its grain.
    pub tone: [Vec4; 24],
    /// Linear colour of its weathered crust, and the share of an open face it covers.
    pub crust: [Vec4; 24],
    /// Metallic, perceptual roughness and reflectance of a fresh face, and 0.
    pub finish: [Vec4; 24],
}

impl Default for StonesUniform {
    /// Returns the block of every mineral, from [`Mineral::look`] and [`Mineral::linear`].
    fn default() -> Self {
        let look = |i: usize| Mineral::ALL[i].look();
        let crust = |i: usize| {
            let [r, g, b] = look(i).crust;
            LinearRgba::from(Srgba::rgb(r, g, b))
        };
        Self {
            tone: std::array::from_fn(|i| {
                Vec3::from_array(Mineral::ALL[i].linear()).extend(look(i).grain as u8 as f32)
            }),
            crust: std::array::from_fn(|i| crust(i).to_vec3().extend(look(i).weather)),
            finish: std::array::from_fn(|i| {
                let l = look(i);
                Vec4::new(l.metallic, l.roughness, l.reflectance(), 0.0)
            }),
        }
    }
}

/// Feeds the place of the pattern and the mark of a stone mesh to the vertex stage, with the shader def
/// `GROUND_STONE`, and leaves a mesh without them as it is.
pub(super) fn carry_stone(
    descriptor: &mut RenderPipelineDescriptor,
    layout: &MeshVertexBufferLayoutRef,
) -> Result<(), SpecializedMeshPipelineError> {
    let stone = [
        ATTRIBUTE_STONE_AT.at_shader_location(STONE_AT_AT),
        ATTRIBUTE_STONE.at_shader_location(STONE_AT),
    ];
    carry(descriptor, layout, &stone, "GROUND_STONE")
}

/// The material of a mineral node: the standard material, whose glow the grey ramp scales face by face,
/// under the surface of its stone.
pub type NodeMaterial = ExtendedMaterial<StandardMaterial, Facets>;

/// What the node material adds to the standard one: the table of the minerals.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Facets {
    /// The minerals, at the binding the ground material keeps them at too.
    #[uniform(115)]
    pub stones: StonesUniform,
}

impl MaterialExtension for Facets {
    /// Points at the vertex stage of the ground, which hands on the place of the pattern and the mark.
    fn vertex_shader() -> ShaderRef {
        "embedded://abstractions/world/ground/vertex.wesl".into()
    }

    /// Points at the fragment stage of a node.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/world/ground/node.wesl".into()
    }

    /// Feeds the stone attributes of a node mesh to the vertex stage.
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        carry_stone(descriptor, layout)
    }
}
