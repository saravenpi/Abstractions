//! Tests of the parent shape of a coarse node: at factor 1 the node is drawn exactly as its parent
//! draws that ground, position, normal and colour, and a node with the grid of its parent has none.
//!
//! Rewritten on purpose: the parent shape was a Bevy morph target with the parent colour in the uv
//! sets; it is now three plain vertex attributes, and no mesh has a morph target.

use bevy::math::DVec3;
use bevy::mesh::{MeshVertexAttribute, VertexAttributeValues};
use bevy::prelude::*;

use super::smooth::TERRAIN;
use super::tests_globe::{globe, view};
use super::tests_parent::Parents;
use super::*;
use crate::world::globe::quadtree::parent;
use crate::world::globe::{ChunkId, Face};

/// A node mesh read back.
pub(super) struct Read {
    /// The frame the mesh is stored in.
    frame: Frame,
    /// The position of every vertex, in the frame.
    pub(super) at: Vec<Vec3>,
    /// The normal of every vertex, in the frame.
    pub(super) normal: Vec<Vec3>,
    /// The colour of every vertex.
    pub(super) colour: Vec<Vec4>,
    /// The first and the second uv set.
    uv: [Option<Vec<[f32; 2]>>; 2],
    /// The parent shape.
    pub(super) parents: Option<Parents>,
    /// Whether the mesh has a Bevy morph target.
    targets: bool,
    /// The relief the node keeps for its children.
    relief: Option<Relief>,
    /// Cells along one side of the node.
    cells: usize,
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
        let colour = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(VertexAttributeValues::Float32x4(c)) => c.iter().map(|c| Vec4::from(*c)).collect(),
            _ => panic!("a terrain mesh has vertex colours"),
        };
        Self {
            frame: node_frame(terrain, id),
            at: threes(Mesh::ATTRIBUTE_POSITION),
            normal: threes(Mesh::ATTRIBUTE_NORMAL),
            colour,
            uv: [twos(Mesh::ATTRIBUTE_UV_0), twos(Mesh::ATTRIBUTE_UV_1)],
            parents: Parents::of(&mesh),
            targets: mesh.morph_targets().is_some(),
            relief,
            cells: cells_of(terrain, id),
        }
    }
}

/// Returns a node three levels above the leaves of the 6 km globe, which is drawn with twice the
/// cells of the quarter of its parent, and that parent.
fn pair(terrain: &Terrain) -> (ChunkId, ChunkId) {
    let id = ChunkId {
        face: Face::PosY,
        level: terrain.globe().leaf_level() - 3,
        x: 13,
        y: 18,
    };
    (id, parent(id).expect("the node has a parent"))
}

/// Returns the vertices of the parent, `across` cells a side, that draw vertex `(i, j)` of node `id`
/// with `ratio` of its cells to one of the parent, and their weights: the corners of the triangle of
/// the parent that holds it.
fn blend(
    id: ChunkId,
    (i, j): (usize, usize),
    (ratio, across): (usize, usize),
) -> [(usize, f32); 3] {
    let first = [id.x, id.y].map(|c| (c & 1) as usize * across / 2);
    let last = across / 2 - 1;
    let (ca, cb) = ((i / ratio).min(last), (j / ratio).min(last));
    let (u, v) = (
        (i - ca * ratio) as f32 / ratio as f32,
        (j - cb * ratio) as f32 / ratio as f32,
    );
    let corner = |da: usize, db: usize| (first[0] + ca + da) * (across + 1) + first[1] + cb + db;
    match u + v > 1.0 {
        false => [
            (corner(0, 0), 1.0 - u - v),
            (corner(1, 0), u),
            (corner(0, 1), v),
        ],
        true => [
            (corner(1, 1), u + v - 1.0),
            (corner(0, 1), 1.0 - u),
            (corner(1, 0), 1.0 - v),
        ],
    }
}

/// The node of [`pair`] and its parent, read back, with the cells of the node, the cells of the
/// parent and the cells of the node along one cell of the parent.
pub(super) fn morphing() -> (Read, Read, (usize, usize, usize)) {
    let terrain = view(&globe(), Face::PosY);
    let (id, up) = pair(&terrain);
    let over = Read::of(&terrain, None, up);
    let own = Read::of(&terrain, over.relief.as_ref(), id);
    let (n, across) = (cells_of(&terrain, id), cells_of(&terrain, up));
    (own, over, (n, across, n / (across / 2)))
}

/// Asserts that vertex `(i, j)` of `own`, drawn at factor 1, has the position, the normal and the
/// colour that its parent `over` blends from `weights` there.
fn assert_drawn_as_parent(
    own: &Read,
    over: &Read,
    (i, j): (usize, usize),
    weights: [(usize, f32); 3],
) {
    let v = i * (own.cells + 1) + j;
    let parents = own.parents.as_ref().expect("the node has a parent shape");
    let mix = |f: &dyn Fn(usize) -> Vec4| weights.iter().map(|(k, w)| f(*k) * *w).sum::<Vec4>();
    let drawn = over.frame.origin
        + over.frame.rot * DVec3::from(mix(&|k| over.at[k].extend(0.0)).truncate());
    let p = own.frame.origin + own.frame.rot * DVec3::from(parents.at[v]);
    assert!(
        p.distance(drawn) < 0.01,
        "vertex {i},{j} is {} m off",
        p.distance(drawn)
    );
    let lit = over.frame.rot * DVec3::from(mix(&|k| over.normal[k].extend(0.0)).truncate());
    let turned = own.frame.rot * DVec3::from(parents.normal[v]);
    assert!((turned - lit).length() < 1e-4, "normal of vertex {i},{j}");
    let paint = mix(&|k| over.colour[k]);
    assert!(
        (parents.colour[v] - paint).abs().max_element() < 1e-5,
        "colour of vertex {i},{j}"
    );
}

/// At factor 1 every vertex of the ground of a node lies where its parent draws that point, with the
/// normal and the colour the parent blends there, the sea share included.
#[test]
fn a_node_at_factor_1_is_drawn_as_its_parent() {
    let (own, over, (n, across, ratio)) = morphing();
    let id = pair(&view(&globe(), Face::PosY)).0;
    assert!(ratio >= 2, "{n} cells under {across}");
    let parents = own.parents.as_ref().expect("the node has a parent shape");
    assert_eq!(parents.at.len(), own.at.len());
    assert_eq!(parents.normal.len(), own.at.len());
    assert_eq!(parents.colour.len(), own.at.len());
    assert!(!own.targets, "the node has a Bevy morph target");
    assert!(own.uv.iter().all(Option::is_none), "the node has a uv set");
    for (i, j) in (0..=n).flat_map(|i| (0..=n).map(move |j| (i, j))) {
        assert_drawn_as_parent(&own, &over, (i, j), blend(id, (i, j), (ratio, across)));
    }
}

/// At factor 1 a vertex of a node that the grid of its parent has too is the vertex of the parent.
#[test]
fn a_vertex_at_factor_1_is_the_vertex_of_the_parent() {
    let (own, over, (n, across, ratio)) = morphing();
    let id = pair(&view(&globe(), Face::PosY)).0;
    let parents = own.parents.as_ref().expect("the node has a parent shape");
    let mut shared = 0;
    for (i, j) in (0..=n).flat_map(|i| (0..=n).map(move |j| (i, j))) {
        if i % ratio != 0 || j % ratio != 0 {
            continue;
        }
        let v = i * (n + 1) + j;
        let weights = blend(id, (i, j), (ratio, across));
        let found = weights.into_iter().find(|(_, w)| *w == 1.0);
        let (k, _) = found.expect("a vertex of the parent");
        let p = own.frame.origin + own.frame.rot * DVec3::from(parents.at[v]);
        assert!(p.distance(over.frame.origin + over.frame.rot * DVec3::from(over.at[k])) < 0.01);
        shared += 1;
    }
    assert_eq!(shared, (across / 2 + 1).pow(2));
}

/// A whole face has no parent, and a leaf is drawn on the very grid of its parent, which keeps no
/// relief for it: neither has a parent shape nor a uv set, and a node built without the relief of
/// its parent has none either. None has a Bevy morph target. All carry their colours as vertex colours.
#[test]
fn a_node_with_nothing_to_morph_to_has_no_parent_shape() {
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
        assert!(read.parents.is_none(), "{node:?} has a parent shape");
        assert!(!read.targets, "{node:?} has a Bevy morph target");
        assert!(read.uv.iter().all(Option::is_none), "{node:?} has a uv set");
        assert!(
            read.colour
                .iter()
                .all(|c| c.w >= TERRAIN && c.w <= TERRAIN + 1.0)
        );
    }
    assert!(Read::of(&terrain, None, face).relief.is_some());
}
