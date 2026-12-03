//! The vertices of the sheet of soft sprites: [`QUADS`] quads of four corners, written here each frame
//! and copied into the one mesh without changing its size. A quad left empty is folded to nothing.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, MeshVertexAttribute, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use super::quad::{Corner, Quad};
use super::tune::QUADS;

/// Vertices of the sheet: four a quad.
pub const VERTICES: usize = QUADS * 4;

/// The vertices of the sheet, sized once.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Strip {
    /// Positions in the frame of the sheet.
    pub positions: Vec<[f32; 3]>,
    /// Normals the corners are lit by.
    pub normals: Vec<[f32; 3]>,
    /// Linear colours with opacity.
    pub colours: Vec<[f32; 4]>,
    /// Places in the sprite, for the round falloff.
    pub places: Vec<[f32; 2]>,
    /// Heights over the ground and fade lengths, or minus the wetness.
    pub fades: Vec<[f32; 2]>,
}

impl Strip {
    /// Sizes the strip to the sheet, once, and folds every quad to nothing.
    pub fn clear(&mut self) {
        self.positions.resize(VERTICES, [0.0; 3]);
        self.normals.resize(VERTICES, [0.0, 1.0, 0.0]);
        self.colours.resize(VERTICES, [0.0; 4]);
        self.places.resize(VERTICES, [0.0; 2]);
        self.fades.resize(VERTICES, [0.0; 2]);
        self.positions.fill([0.0; 3]);
        self.colours.fill([0.0; 4]);
    }

    /// Writes `quad` as quad `index` of the sheet; nothing past the last.
    pub fn lay(&mut self, index: usize, quad: &Quad) {
        if index >= QUADS {
            return;
        }
        for (k, corner) in quad.iter().enumerate() {
            let Corner {
                at,
                normal,
                colour,
                uv,
                fade,
            } = *corner;
            let v = index * 4 + k;
            self.positions[v] = at.to_array();
            self.normals[v] = normal.to_array();
            self.colours[v] = colour;
            self.places[v] = uv;
            self.fades[v] = fade;
        }
    }
}

/// Builds the mesh of the sheet once: every vertex at the origin and clear, two triangles a quad.
pub fn mesh() -> Mesh {
    let indices = (0..QUADS as u32)
        .flat_map(|q| [0, 1, 2, 0, 2, 3].map(|k| q * 4 + k))
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; VERTICES])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; VERTICES])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; VERTICES])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]; VERTICES])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0f32; 2]; VERTICES])
    .with_inserted_indices(Indices::U32(indices))
}

/// Returns the values of a buffer of three floats a vertex.
fn threes(values: &mut VertexAttributeValues) -> Option<&mut Vec<[f32; 3]>> {
    if let VertexAttributeValues::Float32x3(v) = values {
        Some(v)
    } else {
        None
    }
}

/// Returns the values of a buffer of four floats a vertex.
fn fours(values: &mut VertexAttributeValues) -> Option<&mut Vec<[f32; 4]>> {
    if let VertexAttributeValues::Float32x4(v) = values {
        Some(v)
    } else {
        None
    }
}

/// Returns the values of a buffer of two floats a vertex.
fn twos(values: &mut VertexAttributeValues) -> Option<&mut Vec<[f32; 2]>> {
    if let VertexAttributeValues::Float32x2(v) = values {
        Some(v)
    } else {
        None
    }
}

/// The buffer of one attribute of a mesh, and how to read its values.
type Buffer<T> = (
    MeshVertexAttribute,
    fn(&mut VertexAttributeValues) -> Option<&mut Vec<T>>,
);

/// Copies `from` into the buffer `to` of `mesh`, when it has one of that size.
fn copy<T: Copy>(mesh: &mut Mesh, (attribute, pick): Buffer<T>, from: &[T]) {
    let Ok(values) = mesh.try_attribute_mut(attribute) else {
        return;
    };
    if let Some(to) = pick(values).filter(|to| to.len() == from.len()) {
        to.copy_from_slice(from);
    }
}

/// Copies `strip` into the vertex buffers of `mesh` without changing their size.
pub fn write(mesh: &mut Mesh, strip: &Strip) {
    copy(mesh, (Mesh::ATTRIBUTE_POSITION, threes), &strip.positions);
    copy(mesh, (Mesh::ATTRIBUTE_NORMAL, threes), &strip.normals);
    copy(mesh, (Mesh::ATTRIBUTE_COLOR, fours), &strip.colours);
    copy(mesh, (Mesh::ATTRIBUTE_UV_0, twos), &strip.places);
    copy(mesh, (Mesh::ATTRIBUTE_UV_1, twos), &strip.fades);
}
