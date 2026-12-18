//! Degenerate zero-area mesh used to hide overridden procedural sub-parts while keeping a valid
//! PBR vertex layout for depth and normal prepasses.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// Returns an invisible degenerate triangle carrying position, normal and UV attributes so
/// `pbr_prepass_pipeline` validates and no empty-mesh warning is logged.
pub fn empty_mesh() -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0_f32; 3]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0_f32, 1.0, 0.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0_f32; 2]; 3])
    .with_inserted_indices(Indices::U32(vec![0, 0, 0]))
}
