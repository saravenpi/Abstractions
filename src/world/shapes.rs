//! A flat-shaded triangle soup builder for props, rocks and the far bake, colored through the lookup texture.
//! A stone marks its faces with its mineral, so the ground shader lays the surface of that mineral on them.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::colormap;
use super::ground::stoned;
use super::rocks::Mineral;

/// Converts an sRGB color to the linear RGBA array passed to the color lookup.
pub fn srgb(r: f32, g: f32, b: f32) -> [f32; 4] {
    LinearRgba::from(Color::srgb(r, g, b)).to_f32_array()
}

/// Scales an sRGB color by `tone` and converts it to a linear RGBA color.
pub fn shade(rgb: [f32; 3], tone: f32) -> [f32; 4] {
    srgb(
        (rgb[0] * tone).min(1.0),
        (rgb[1] * tone).min(1.0),
        (rgb[2] * tone).min(1.0),
    )
}

/// Non-indexed triangles with one flat normal per triangle.
#[derive(Default, Clone)]
pub struct FlatMesh {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    stone: Vec<[u8; 4]>,
}

impl FlatMesh {
    /// Adds a counter-clockwise triangle and returns its unit normal.
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, color: [f32; 4]) -> Vec3 {
        let normal = (b - a).cross(c - a).normalize_or_zero();
        self.positions
            .extend([a.to_array(), b.to_array(), c.to_array()]);
        self.normals.extend([normal.to_array(); 3]);
        self.uvs.extend([colormap::uv(color); 3]);
        self.stone.extend([[0; 4]; 3]);
        normal
    }

    /// Returns how many corners the mesh holds, three per triangle.
    pub fn corners(&self) -> usize {
        self.positions.len()
    }

    /// Marks every corner from corner `from` on as stone `mineral`: the mineral itself when `body`, its host
    /// rock when not. Each face also keeps how far it turns up, toward the sky, which the crust follows.
    pub fn mark(&mut self, from: usize, mineral: Mineral, body: bool) {
        let id = mineral as u8 + 1;
        let tail = self.stone[from..].iter_mut().zip(&self.normals[from..]);
        for (mark, normal) in tail {
            let up = (normal[1].clamp(0.0, 1.0) * 255.0).round() as u8;
            *mark = [id, if body { 255 } else { 0 }, up, 0];
        }
    }

    /// Appends the triangles of `other`, every corner moved by `map`, which keeps the winding: each face takes
    /// the normal of its moved corners and keeps its colour and mark.
    pub fn append_mapped(&mut self, other: &FlatMesh, map: &dyn Fn(Vec3) -> Vec3) {
        let tris = other.positions.as_chunks::<3>().0.iter();
        let looks = other
            .uvs
            .as_chunks::<3>()
            .0
            .iter()
            .zip(other.stone.as_chunks::<3>().0);
        for (corners, (uvs, marks)) in tris.zip(looks) {
            let [a, b, c] = corners.map(|p| map(Vec3::from(p)));
            let normal = (b - a).cross(c - a).normalize_or_zero();
            self.positions.extend([a, b, c].map(|p| p.to_array()));
            self.normals.extend([normal.to_array(); 3]);
            self.uvs.extend_from_slice(uvs);
            self.stone.extend_from_slice(marks);
        }
    }

    /// Converts the triangles into a Bevy mesh, with the marks of a stone and the place its pattern is read at,
    /// its own corners, when any face is marked.
    pub fn into_mesh(self) -> Mesh {
        let marked = self.stone.iter().any(|mark| mark[0] > 0);
        let at = if marked {
            self.positions.clone()
        } else {
            Vec::new()
        };
        let mesh = textured_mesh(self.positions, self.normals, self.uvs);
        stoned(mesh, self.stone, at)
    }
}

/// Builds a mesh from non-indexed triangles: position, normal, uv, tangent and `u32` indices.
pub fn textured_mesh(positions: Vec<[f32; 3]>, normals: Vec<[f32; 3]>, uvs: Vec<[f32; 2]>) -> Mesh {
    let count = positions.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, vec![[1.0, 0.0, 0.0, 1.0]; count])
    .with_inserted_indices(Indices::U32((0..count as u32).collect()))
}
