//! A smooth sheet as plain data: shared corners with their own normal, tangent, atlas coordinate and colour,
//! and three corner numbers per triangle. The near look of a plant is two sheets, its wood and its leaves.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// A smooth-shaded mesh: one entry per corner in every list, and three corner numbers per triangle.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Sheet {
    /// Corner positions in metres.
    pub points: Vec<[f32; 3]>,
    /// Unit normals.
    pub normals: Vec<[f32; 3]>,
    /// Unit tangents along the `u` of the atlas, and the sign of the bitangent.
    pub tangents: Vec<[f32; 4]>,
    /// Atlas coordinates.
    pub uvs: Vec<[f32; 2]>,
    /// Linear RGB colours, opaque.
    pub colours: Vec<[f32; 4]>,
    /// Corner numbers, three per triangle, wound counter-clockwise seen from the front.
    pub corners: Vec<u32>,
}

impl Sheet {
    /// Adds a corner at `at` and returns its number. `frame` holds its normal, the direction its `u` grows
    /// in and the direction its `v` grows in; `uv` is its place in the atlas and `colour` its linear RGB.
    pub fn corner(&mut self, at: Vec3, frame: [Vec3; 3], uv: [f32; 2], colour: [f32; 3]) -> u32 {
        let [normal, along, across] = frame;
        let normal = normal.normalize_or(Vec3::Y);
        let tangent = along
            .reject_from(normal)
            .normalize_or(normal.any_orthonormal_vector());
        let sign = if normal.cross(tangent).dot(across) < 0.0 {
            -1.0
        } else {
            1.0
        };
        self.points.push(at.to_array());
        self.normals.push(normal.to_array());
        self.tangents.push([tangent.x, tangent.y, tangent.z, sign]);
        self.uvs.push(uv);
        self.colours.push([colour[0], colour[1], colour[2], 1.0]);
        (self.points.len() - 1) as u32
    }

    /// Adds the two triangles of the four corners `[a, b, c, d]`, given counter-clockwise.
    pub fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.corners.extend([a, b, c, a, c, d]);
    }

    /// Returns how many triangles the sheet has.
    pub fn tris(&self) -> usize {
        self.corners.len() / 3
    }

    /// Appends `other` scaled by `scale`, turned by `rot` and moved to `origin`.
    pub fn lay(&mut self, other: &Sheet, (origin, rot): (Vec3, Quat), scale: f32) {
        let first = self.points.len() as u32;
        let moved = |p: &[f32; 3]| (origin + rot * (Vec3::from(*p) * scale)).to_array();
        self.points.extend(other.points.iter().map(moved));
        let turned = |n: &[f32; 3]| (rot * Vec3::from(*n)).to_array();
        self.normals.extend(other.normals.iter().map(turned));
        let combed = |t: &[f32; 4]| {
            let along = rot * Vec3::new(t[0], t[1], t[2]);
            [along.x, along.y, along.z, t[3]]
        };
        self.tangents.extend(other.tangents.iter().map(combed));
        self.uvs.extend_from_slice(&other.uvs);
        self.colours.extend_from_slice(&other.colours);
        self.corners.extend(other.corners.iter().map(|c| c + first));
    }

    /// Converts the sheet into a mesh with normals, tangents, atlas coordinates and vertex colours.
    pub fn into_mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, self.tangents)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.corners))
    }
}
