//! Meshes of creature parts, one shared by every individual of a species: flat-shaded and coloured
//! per face from their tissue for animals seen from afar, and a smooth, finely divided skin with hide
//! coordinates for those near the camera.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

pub use super::cover::Covers;
use crate::life::body::{self, Part};
use crate::life::{Species, Tissue};

/// Returns the mesh of `part` made of `tissue`, blending two-tone coat patterns with `accent`, in the
/// frame of the part: tapers, spikes and fans hang along -Y from the socket at the origin, blocks and
/// balls are centred on it.
pub fn part_mesh_toned(part: &Part, tissue: &Tissue, accent: Option<&Tissue>) -> Mesh {
    let soup = body::soup_toned(part, tissue, accent);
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
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32((0..count).collect()))
}

/// Returns the number of triangles of the mesh of `part`, for budgets.
pub fn triangles(part: &Part) -> usize {
    body::triangles(part)
}

/// Returns the near mesh of part `index` of `species`, in the frame of the part: smooth normals, hide
/// coordinates and tangents for the detail of its covering, and its colours. Nothing for a part with
/// no tissue.
pub fn fine_mesh(species: &Species, index: usize) -> Option<Mesh> {
    let skin = body::fine::skin(species, index)?;
    let points: Vec<[f32; 3]> = skin.points.iter().map(|p| p.to_array()).collect();
    let normals: Vec<[f32; 3]> = skin.normals.iter().map(|n| n.to_array()).collect();
    let colours: Vec<[f32; 4]> = skin
        .colours
        .iter()
        .map(|c| [c[0], c[1], c[2], 1.0])
        .collect();
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, skin.uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, skin.tangents)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(skin.corners));
    Some(mesh)
}
