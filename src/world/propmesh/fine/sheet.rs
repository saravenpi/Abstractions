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
    /// How a corner sways in the wind: the metres it swings under a full push, and its phase from 0 to 1.
    /// Wood stands still and keeps zero.
    pub sways: Vec<[f32; 2]>,
    /// The stone mark of every corner, all zero on a prop that is no stone.
    pub stone: Vec<[u8; 4]>,
    /// Where the stone pattern of every corner is read, in metres.
    pub stone_at: Vec<[f32; 3]>,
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
        self.sways.push([0.0; 2]);
        self.stone.push([0; 4]);
        self.stone_at.push([0.0; 3]);
        (self.points.len() - 1) as u32
    }

    /// Makes the last corner added sway: `mark` holds the metres it swings and its phase.
    pub fn swing(&mut self, mark: [f32; 2]) {
        if let Some(last) = self.sways.last_mut() {
            *last = mark;
        }
    }

    /// Gives the last corner added the stone mark `stone` and pattern coordinate `at`.
    pub fn mark(&mut self, stone: [u8; 4], at: [f32; 3]) {
        if let Some(last) = self.stone.last_mut() {
            *last = stone;
        }
        if let Some(last) = self.stone_at.last_mut() {
            *last = at;
        }
    }

    /// Adds the two triangles of the four corners `[a, b, c, d]`, given counter-clockwise.
    pub fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.corners.extend([a, b, c, a, c, d]);
    }

    /// Returns how many triangles the sheet has.
    pub fn tris(&self) -> usize {
        self.corners.len() / 3
    }

    /// Appends `other` scaled by `scale`, turned by `rot` and moved to `origin`, its colours times `tone`
    /// and each corner `y` metres over its ground first moved by `bend * y * y`.
    pub fn lay(
        &mut self,
        other: &Sheet,
        (origin, rot): (Vec3, Quat),
        scale: f32,
        (tone, bend): ([f32; 3], Vec3),
    ) {
        let first = self.points.len() as u32;
        let moved = |p: &[f32; 3]| {
            let (local, y) = (Vec3::from(*p), p[1].max(0.0));
            (origin + rot * ((local + bend * (y * y)) * scale)).to_array()
        };
        self.points.extend(other.points.iter().map(moved));
        let turned = |n: &[f32; 3]| (rot * Vec3::from(*n)).to_array();
        self.normals.extend(other.normals.iter().map(turned));
        let combed = |t: &[f32; 4]| {
            let along = rot * Vec3::new(t[0], t[1], t[2]);
            [along.x, along.y, along.z, t[3]]
        };
        self.tangents.extend(other.tangents.iter().map(combed));
        self.uvs.extend_from_slice(&other.uvs);
        let toned = |c: &[f32; 4]| [c[0] * tone[0], c[1] * tone[1], c[2] * tone[2], c[3]];
        self.colours.extend(other.colours.iter().map(toned));
        let swung = |m: &[f32; 2]| [m[0] * scale, m[1]];
        self.sways.extend(other.sways.iter().map(swung));
        self.stone.extend_from_slice(&other.stone);
        self.stone_at.extend_from_slice(&other.stone_at);
        self.corners.extend(other.corners.iter().map(|c| c + first));
    }

    /// Converts the sheet into a mesh with normals, tangents, atlas coordinates and vertex colours, and
    /// with its sways as a second uv set when any corner sways, and stone marks when it holds stones.
    pub fn into_mesh(self) -> Mesh {
        let swaying = self.sways.iter().any(|mark| mark[0] != 0.0);
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, self.tangents)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.corners));
        let mesh = match swaying {
            true => mesh.with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.sways),
            false => mesh,
        };
        crate::world::ground::stoned(mesh, self.stone, self.stone_at)
    }
}
