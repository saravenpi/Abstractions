//! Tests of the morph target of a coarse node: at factor 1 the node is drawn exactly as its parent
//! draws that ground, vertex, normal and colour, and a node with the grid of its parent has none.

use bevy::math::DVec3;
use bevy::mesh::morph::MorphAttributes;
use bevy::mesh::{MeshVertexAttribute, VertexAttributeValues};
use bevy::prelude::*;

use super::tests_globe::{globe, view};
use super::*;
use crate::world::globe::quadtree::parent;
use crate::world::globe::{ChunkId, Face};

/// A node mesh read back.
struct Read {
    /// The frame the mesh is stored in.
    frame: Frame,
    /// The position of every vertex, in the frame.
    at: Vec<Vec3>,
    /// The normal of every vertex, in the frame.
    normal: Vec<Vec3>,
    /// The first and the second uv set.
    uv: [Option<Vec<[f32; 2]>>; 2],
    /// The morph target.
    morphs: Option<Vec<MorphAttributes>>,
    /// The relief the node keeps for its children.
    relief: Option<Relief>,
}

impl Read {
    /// Builds the mesh of node `id`, with the shape of its parent when `over`, the relief of that
    /// parent, is given, and reads it.
    fn of(terrain: &Terrain, over: Option<&Relief>, id: ChunkId) -> Self {
        let (mesh, relief) = morphing_mesh(terrain, over, id);
        let threes = |attribute: MeshVertexAttribute| -> Vec<Vec3> {
            let values = mesh.attribute(attribute).and_then(|a| a.as_float3());
            let values = values.expect("a float3 attribute");
            values.iter().map(|p| Vec3::from(*p)).collect()
        };
        let twos = |attribute: MeshVertexAttribute| match mesh.attribute(attribute) {
            Some(VertexAttributeValues::Float32x2(uvs)) => Some(uvs.clone()),
            _ => None,
        };
        Self {
            frame: node_frame(terrain, id),
            at: threes(Mesh::ATTRIBUTE_POSITION),
            normal: threes(Mesh::ATTRIBUTE_NORMAL),
            uv: [twos(Mesh::ATTRIBUTE_UV_0), twos(Mesh::ATTRIBUTE_UV_1)],
            morphs: mesh.morph_targets().cloned(),
            relief,
        }
    }

    /// Returns the planet position of vertex `v` moved by `shift` in the frame of the mesh.
    fn point(&self, v: usize, shift: Vec3) -> DVec3 {
        self.frame.origin + self.frame.rot * (self.at[v] + shift).as_dvec3()
    }
}

/// Returns a node two levels above the leaves of the 6 km globe, which is drawn with twice the
/// cells of the quarter of its parent, and that parent.
fn pair(terrain: &Terrain) -> (ChunkId, ChunkId) {
    let id = ChunkId {
        face: Face::PosY,
        level: terrain.globe().leaf_level() - 2,
        x: 13,
        y: 18,
    };
    (id, parent(id).expect("the node has a parent"))
}

/// Returns the index in the mesh of the parent of the triangle that holds triangle `half` of cell
/// `(i, j)` of node `id`: the one under its centroid. The node has `ratio` cells along one cell of
/// its parent, which has `across` cells per side.
fn holder(
    id: ChunkId,
    (i, j, half): (usize, usize, usize),
    (ratio, across): (usize, usize),
) -> usize {
    let first = [id.x, id.y].map(|c| (c & 1) as usize * across / 2);
    let (a, b) = (first[0] + i / ratio, first[1] + j / ratio);
    let thirds = 3 * (i % ratio) + 3 * (j % ratio) + 2 + 2 * half;
    (a * across + b) * 2 + usize::from(thirds > 3 * ratio)
}

/// Returns true when `p`, a point of the plane of `tri`, lies inside it or on its edge.
fn inside(tri: [DVec3; 3], p: DVec3) -> bool {
    let flat = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
    let share = |a: DVec3, b: DVec3| (a - p).cross(b - p).dot(flat) / flat.length_squared();
    let shares = [
        share(tri[1], tri[2]),
        share(tri[2], tri[0]),
        share(tri[0], tri[1]),
    ];
    shares.iter().all(|share| *share > -1e-3)
}

/// At factor 1 every vertex of the ground of a node lies on the triangle of the mesh of its parent
/// that holds its own triangle, with the normal and the colour the parent gives that triangle.
#[test]
fn a_node_at_factor_1_is_drawn_as_its_parent() {
    let terrain = view(&globe(), Face::PosY);
    let (id, up) = pair(&terrain);
    let over = Read::of(&terrain, None, up);
    let own = Read::of(&terrain, over.relief.as_ref(), id);
    let (n, across) = (cells_of(&terrain, id), cells_of(&terrain, up));
    let ratio = n / (across / 2);
    assert!(ratio >= 2, "{n} cells under {across}");
    let morphs = own.morphs.as_ref().expect("the node has a morph target");
    let far = own.uv[1]
        .as_ref()
        .expect("the node has the colours of its parent");
    let colours = over.uv[0].as_ref().expect("the parent has colours");
    assert_eq!(morphs.len(), own.at.len());
    for t in 0..n * n * 2 {
        let held = holder(id, (t / 2 / n, t / 2 % n, t % 2), (ratio, across)) * 3;
        let tri = [0, 1, 2].map(|k| over.point(held + k, Vec3::ZERO));
        let flat = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalize();
        let lit = over.frame.rot * over.normal[held].as_dvec3();
        for v in t * 3..t * 3 + 3 {
            let p = own.point(v, morphs[v].position);
            assert!((p - tri[0]).dot(flat).abs() < 0.05, "vertex {v} is off");
            assert!(inside(tri, p), "vertex {v} left triangle {held}");
            let turned = own.frame.rot * (own.normal[v] + morphs[v].normal).as_dvec3();
            assert!((turned - lit).length() < 1e-3, "normal of vertex {v}");
            assert_eq!(far[v], colours[held], "colour of vertex {v}");
        }
    }
}

/// At factor 1 a vertex of a node that the grid of its parent has too is the vertex of the parent,
/// and the skirts move with their edge without turning their light.
#[test]
fn a_vertex_at_factor_1_is_the_vertex_of_the_parent() {
    let terrain = view(&globe(), Face::PosY);
    let (id, up) = pair(&terrain);
    let over = Read::of(&terrain, None, up);
    let own = Read::of(&terrain, over.relief.as_ref(), id);
    let (n, across) = (cells_of(&terrain, id), cells_of(&terrain, up));
    let ratio = n / (across / 2);
    let morphs = own.morphs.as_ref().expect("the node has a morph target");
    let corners = [[[0, 0], [0, 1], [1, 0]], [[1, 0], [0, 1], [1, 1]]];
    let mut shared = 0;
    for t in 0..n * n * 2 {
        let (i, j, half) = (t / 2 / n, t / 2 % n, t % 2);
        let held = holder(id, (i, j, half), (ratio, across)) * 3;
        let tri = [0, 1, 2].map(|k| over.point(held + k, Vec3::ZERO));
        for (k, [di, dj]) in corners[half].into_iter().enumerate() {
            if (i + di) % ratio != 0 || (j + dj) % ratio != 0 {
                continue;
            }
            let p = own.point(t * 3 + k, morphs[t * 3 + k].position);
            assert!(tri.iter().any(|corner| corner.distance(p) < 0.02));
            shared += 1;
        }
    }
    assert!(shared >= (across / 2 + 1).pow(2), "{shared} shared");
    let skirts = &morphs[n * n * 6..];
    assert!(skirts.iter().all(|skirt| skirt.normal == Vec3::ZERO));
    assert!(skirts.iter().any(|skirt| skirt.position != Vec3::ZERO));
}

/// A whole face has no parent, and a leaf is drawn on the very grid of its parent, which keeps no
/// relief for it: neither has a morph target nor a second uv set, and a node built without the
/// relief of its parent has none either.
#[test]
fn a_node_with_nothing_to_morph_to_has_no_morph_target() {
    let terrain = view(&globe(), Face::PosY);
    let (id, _) = pair(&terrain);
    let leaf = ChunkId {
        level: terrain.globe().leaf_level(),
        ..id
    };
    let face = ChunkId {
        level: 0,
        x: 0,
        y: 0,
        ..id
    };
    let above = parent(leaf).expect("a leaf has a parent");
    let above = Read::of(&terrain, None, above);
    assert!(
        above.relief.is_none(),
        "the parent of a leaf keeps a relief"
    );
    for node in [leaf, face, id] {
        let read = Read::of(&terrain, above.relief.as_ref(), node);
        assert!(read.morphs.is_none(), "{node:?} has a morph target");
        assert!(read.uv[1].is_none(), "{node:?} has a second uv set");
        assert!(read.uv[0].is_some());
    }
    assert!(Read::of(&terrain, None, face).relief.is_some());
}
