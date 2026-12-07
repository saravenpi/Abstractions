//! Flat-shaded triangles, each with its paint: what every piece of the base is drawn with. Every box and
//! bar drawn is also kept as a box, which the draft makes solid.
//!
//! Each triangle also carries what the hull shader reads (`hull.wesl`): where it lies on its face in
//! metres, which finish it has, whether it is the chamfer of an edge, whether it faces up, and how high
//! it stands above the ground. See [`super::hull`].

use bevy::asset::RenderAssetUsages;
use bevy::math::Affine3A;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::block::Block;
use super::paint::Paint;
use super::tune::FACING_UP;

/// One triangle as drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tri {
    /// Corners, wound counter-clockwise seen from outside.
    p: [Vec3; 3],
    /// Paint of the triangle.
    paint: Paint,
    /// Where each corner lies on the face, in metres, in the frame the piece was drawn in.
    uv: [Vec2; 3],
    /// Whether the triangle is the chamfer of an edge or a corner.
    edge: bool,
    /// Whether the triangle faces up in the frame the piece was drawn in.
    up: bool,
    /// Height in metres of each corner above the ground under it.
    rise: [f32; 3],
}

/// Triangles wound counter-clockwise seen from outside, each with its paint.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Soup {
    /// Every triangle.
    tris: Vec<Tri>,
    /// The box of every box, bar and free shape drawn.
    boxes: Vec<Block>,
}

impl Soup {
    /// Adds a triangle wound so that its front faces the direction `out`, the chamfer of an edge when
    /// `edge` holds. Each corner lies on the face across and up on a wall, along the two level axes on a
    /// floor.
    pub fn facet(&mut self, p: [Vec3; 3], out: Vec3, paint: Paint, edge: bool) {
        let normal = (p[1] - p[0]).cross(p[2] - p[0]);
        let front = normal.dot(out) >= 0.0;
        let corners = if front { p } else { [p[0], p[2], p[1]] };
        let facing = normal.normalize_or_zero() * if front { 1.0 } else { -1.0 };
        let a = facing.abs();
        let planar = |c: Vec3| match (a.y >= a.x && a.y >= a.z, a.x >= a.z) {
            (true, _) => c.xz(),
            (false, true) => Vec2::new(c.z, c.y),
            (false, false) => c.xy(),
        };
        self.tris.push(Tri {
            p: corners,
            paint,
            uv: corners.map(planar),
            edge,
            up: facing.y > FACING_UP,
            rise: [0.0; 3],
        });
    }

    /// Adds a quad wound so that its front faces the direction `out`, the chamfer of an edge when `edge`
    /// holds.
    pub(super) fn facets(&mut self, p: [Vec3; 4], out: Vec3, paint: Paint, edge: bool) {
        self.facet([p[0], p[1], p[2]], out, paint, edge);
        self.facet([p[0], p[2], p[3]], out, paint, edge);
    }

    /// Adds a quad wound so that its front faces the direction `out`.
    pub fn quad(&mut self, p: [Vec3; 4], out: Vec3, paint: Paint) {
        self.facets(p, out, paint, false);
    }

    /// Records `block` as the body of a shape drawn from single triangles and quads.
    pub fn body(&mut self, block: Block) {
        self.boxes.push(block);
    }

    /// Returns the box of every box, bar and free shape drawn so far.
    pub fn boxes(&self) -> &[Block] {
        &self.boxes
    }

    /// Sets how high each corner stands above the ground: `rise` of the corner moved by `pose`.
    pub fn rest(&mut self, pose: Affine3A, mut rise: impl FnMut(Vec3) -> f32) {
        for tri in &mut self.tris {
            tri.rise = tri.p.map(|p| rise(pose.transform_point3(p)));
        }
    }

    /// Adds the triangles of `other`, moved by `pose`. Its boxes stay behind.
    pub fn merge(&mut self, other: &Soup, pose: Affine3A) {
        let moved = |tri: &Tri| Tri {
            p: tri.p.map(|p| pose.transform_point3(p)),
            ..*tri
        };
        self.tris.extend(other.tris.iter().map(moved));
    }

    /// Converts the triangles into a mesh with flat normals, linear vertex colours, the place of each
    /// corner on its face in the first uv set and, in the second, the code of the finish and the rise
    /// above the ground, see [`Paint::code`].
    pub fn into_mesh(self) -> Mesh {
        let count = self.tris.len() as u32 * 3;
        let flat = |t: &Tri| {
            let [a, b, c] = t.p;
            [(b - a).cross(c - a).normalize_or_zero().to_array(); 3]
        };
        let linear = |t: &Tri| [t.paint.linear(); 3];
        let code = |t: &Tri| t.rise.map(|rise| [t.paint.code(t.edge, t.up), rise]);
        let positions: Vec<[f32; 3]> = self
            .tris
            .iter()
            .flat_map(|t| t.p.map(|p| p.to_array()))
            .collect();
        let normals: Vec<[f32; 3]> = self.tris.iter().flat_map(flat).collect();
        let colors: Vec<[f32; 4]> = self.tris.iter().flat_map(linear).collect();
        let uvs: Vec<[f32; 2]> = self
            .tris
            .iter()
            .flat_map(|t| t.uv.map(|uv| uv.to_array()))
            .collect();
        let codes: Vec<[f32; 2]> = self.tris.iter().flat_map(code).collect();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, codes)
        .with_inserted_indices(Indices::U32((0..count).collect()))
    }
}
