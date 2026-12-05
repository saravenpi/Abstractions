//! Meshes of creature parts, one shared by every individual of a species: flat-shaded and coloured
//! per face from their tissue for animals seen from afar, and a smooth, finely divided skin with hide
//! coordinates for those near the camera.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

pub use super::cover::{Covers, HideMaterial, TuftMaterial, plugin as hide_plugin};
pub use super::skin::{Cut, hide_binds, hide_meshes};
use crate::life::Species;
use crate::life::body::fine::Skin;
use crate::life::body::{self, Part};

/// Returns the mesh of part `index` of `species` seen from afar, in the frame of the part: its plain
/// shape, flat-shaded, each face in the colour its near skin has there. Tapers, spikes and fans hang
/// along -Y from the socket at the origin, blocks and balls are centred on it. Nothing for a part with
/// no tissue.
pub fn far_mesh(species: &Species, index: usize) -> Option<Mesh> {
    let soup = body::fine::far(species, index)?;
    let faces = &soup.faces;
    let positions: Vec<[f32; 3]> = faces
        .iter()
        .flat_map(|f| f.corners.map(|c| c.to_array()))
        .collect();
    let normals: Vec<[f32; 3]> = faces
        .iter()
        .flat_map(|f| [f.normal.to_array(); 3])
        .collect();
    let colours: Vec<[f32; 4]> = faces
        .iter()
        .flat_map(|f| [[f.colour[0], f.colour[1], f.colour[2], 1.0]; 3])
        .collect();
    let count = positions.len() as u32;
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32((0..count).collect()));
    Some(mesh)
}

/// Returns the number of triangles of the mesh of `part`, for budgets.
pub fn triangles(part: &Part) -> usize {
    body::triangles(part)
}

/// Returns the near mesh of part `index` of `species`, in the frame of the part: smooth normals, hide
/// coordinates and tangents for the detail of its covering, its colours, and the shells of its fur.
/// Nothing for a part with no tissue.
pub fn fine_mesh(species: &Species, index: usize) -> Option<Mesh> {
    body::fine::skin(species, index).map(skin_mesh)
}

/// Returns the near mesh of part `index` of `species` without shells of fur, for a material that
/// cannot cut them into clumps. Nothing for a part with no tissue.
pub fn bare_mesh(species: &Species, index: usize) -> Option<Mesh> {
    body::fine::bare(species, index).map(skin_mesh)
}

/// Returns the mesh of `skin`, in the frame of its part.
pub(super) fn skin_mesh(skin: Skin) -> Mesh {
    let points: Vec<[f32; 3]> = skin.points.iter().map(|p| p.to_array()).collect();
    let normals: Vec<[f32; 3]> = skin.normals.iter().map(|n| n.to_array()).collect();
    let colours: Vec<[f32; 4]> = skin
        .colours
        .iter()
        .map(|c| [c[0], c[1], c[2], 1.0])
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, skin.uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, skin.tangents)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(skin.corners))
}
