//! The smooth terrain mesh builder: indexed triangles over shared vertices, each with its own normal
//! and colour, which the rasteriser blends across the triangles so the ground shows no facet.
//!
//! What a terrain vertex carries, and how `ground.wesl` reads it:
//! - the normal of the ground under it, from the slope of the height it is drawn from;
//! - its linear colour in [`Mesh::ATTRIBUTE_COLOR`], with in alpha [`TERRAIN`] plus the share of the
//!   flat sea at the vertex, 1 on the sea and 0 on land: the alpha tells terrain from the props that
//!   share the material, and a fragment whose three vertices all lie on the sea draws the open sea;
//! - the shares of the strata over it in [`ATTRIBUTE_STRATA`];
//! - on a detail chunk with turf, how thick the turf grows in the first uv `x` and the wrapped chart
//!   position of the turf in the second uv set;
//! - on a node that morphs to its parent, the shape its parent draws there: the move and the turn of
//!   the normal as the one morph target, and the parent colour, red and green in the first uv set,
//!   blue and the sea share in the second.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::morph::MorphAttributes;
use bevy::mesh::{Indices, MeshVertexAttribute, PrimitiveTopology, VertexFormat};
use bevy::prelude::*;

use crate::world::shapes::FlatMesh;

/// What the alpha of a terrain vertex colour starts from: terrain alpha runs from this, on land, to
/// this plus 1, on the flat sea. Any other mesh drawn with the ground material keeps alpha at 1 or under.
pub const TERRAIN: f32 = 2.0;

/// The shares of the strata over a terrain vertex, each from 0 to 1: rock, scree, snow and sand, the
/// rest open ground.
pub const ATTRIBUTE_STRATA: MeshVertexAttribute =
    MeshVertexAttribute::new("Terrain_Strata", 0x5354_5241_5441, VertexFormat::Float32x4);

/// The shape the parent of a node draws one of its vertices with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Toward {
    /// The move from the vertex to where the parent draws it.
    pub shift: Vec3,
    /// The change from the normal of the vertex to the normal the parent gives it there.
    pub turn: Vec3,
    /// The colour the parent gives it there, alpha as [`TERRAIN`] lays it out.
    pub colour: [f32; 4],
}

/// One terrain vertex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    /// Its position in the frame of the mesh.
    pub at: Vec3,
    /// Its unit normal in the frame of the mesh.
    pub normal: Vec3,
    /// Its linear colour, alpha as [`TERRAIN`] lays it out.
    pub colour: [f32; 4],
    /// The shares of its strata, see [`ATTRIBUTE_STRATA`].
    pub strata: [f32; 4],
    /// The wrapped chart position of its turf and how thick the turf grows there, on a turfed chunk.
    pub turf: Option<[f32; 3]>,
    /// The shape the parent of its node draws it with, on a node that morphs.
    pub toward: Option<Toward>,
}

/// Indexed terrain triangles over shared vertices.
#[derive(Default, Clone)]
pub struct SmoothMesh {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

impl SmoothMesh {
    /// Adds a vertex and returns its index.
    pub fn push(&mut self, vertex: Vertex) -> u32 {
        self.vertices.push(vertex);
        (self.vertices.len() - 1) as u32
    }

    /// Returns the index the next vertex added gets.
    pub fn count(&self) -> u32 {
        self.vertices.len() as u32
    }

    /// Returns the vertex at `index`.
    pub fn vertex(&self, index: u32) -> Vertex {
        self.vertices[index as usize]
    }

    /// Adds the counter-clockwise triangle over the vertices `corners`.
    pub fn tri(&mut self, corners: [u32; 3]) {
        self.indices.extend(corners);
    }

    /// Adds every triangle of this mesh to `flat` with its own flat normal and the mean colour of its
    /// corners: the triangle soup the far ball is baked from. A triangle on the flat sea keeps the sea
    /// colour, since all its corners have it.
    pub fn flatten(&self, flat: &mut FlatMesh) {
        for corners in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = corners.map(|k| self.vertices[k as usize]);
            let mean = |k: usize| (a.colour[k] + b.colour[k] + c.colour[k]) / 3.0;
            flat.tri(a.at, b.at, c.at, [mean(0), mean(1), mean(2), 1.0]);
        }
    }

    /// Converts the triangles into a Bevy mesh: positions, normals, colours, strata and `u32` indices,
    /// and the uv sets and the morph target of a turfed chunk or of a node that morphs.
    pub fn into_mesh(self) -> Mesh {
        let column = |f: fn(&Vertex) -> [f32; 4]| self.vertices.iter().map(f).collect::<Vec<_>>();
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_POSITION,
            self.vertices
                .iter()
                .map(|v| v.at.to_array())
                .collect::<Vec<_>>(),
        )
        .with_inserted_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            self.vertices
                .iter()
                .map(|v| v.normal.to_array())
                .collect::<Vec<_>>(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, column(|v| v.colour))
        .with_inserted_attribute(ATTRIBUTE_STRATA, column(|v| v.strata));
        uvs(&mut mesh, &self.vertices);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

/// Gives `mesh` the uv sets of `vertices`, and their morph target when they have one: the parent's
/// shape when every vertex has one, else the turf when every vertex has one, else nothing.
fn uvs(mesh: &mut Mesh, vertices: &[Vertex]) {
    let towards: Option<Vec<Toward>> = vertices.iter().map(|v| v.toward).collect();
    let turfs: Option<Vec<[f32; 3]>> = vertices.iter().map(|v| v.turf).collect();
    let (first, second): (Vec<[f32; 2]>, Vec<[f32; 2]>) = match (towards, turfs) {
        (Some(towards), _) if !towards.is_empty() => {
            let targets = towards
                .iter()
                .map(|t| MorphAttributes::new(t.shift, t.turn, Vec3::ZERO));
            mesh.set_morph_targets(targets.collect());
            let c = |t: &Toward| t.colour;
            let first = towards.iter().map(|t| [c(t)[0], c(t)[1]]).collect();
            let second = towards
                .iter()
                .map(|t| [c(t)[2], c(t)[3] - TERRAIN])
                .collect();
            (first, second)
        }
        (_, Some(turfs)) if !turfs.is_empty() => {
            let first = turfs.iter().map(|t| [t[2], 0.0]).collect();
            (first, turfs.iter().map(|t| [t[0], t[1]]).collect())
        }
        _ => return,
    };
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, first);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, second);
}

/// Returns one triangle in each vertex layout a terrain mesh can have: a plain node or chunk, a turfed
/// chunk and a node that morphs to its parent. The warm-up draws them behind the boot screen, so no
/// terrain pipeline is first compiled in play.
pub fn warm_samples() -> [Mesh; 3] {
    let colour = [0.5, 0.5, 0.5, TERRAIN];
    let toward = Some(Toward {
        shift: Vec3::ZERO,
        turn: Vec3::ZERO,
        colour,
    });
    let corner = |at: Vec3| Vertex {
        at,
        normal: Vec3::Y,
        colour,
        strata: [0.0; 4],
        turf: None,
        toward: None,
    };
    let build = |dress: &dyn Fn(Vertex) -> Vertex| {
        let mut mesh = SmoothMesh::default();
        for at in [Vec3::ZERO, Vec3::Z, Vec3::X] {
            mesh.push(dress(corner(at)));
        }
        mesh.tri([0, 1, 2]);
        mesh.into_mesh()
    };
    [
        build(&|v| v),
        build(&|v| Vertex {
            turf: Some([0.0; 3]),
            ..v
        }),
        build(&|v| Vertex { toward, ..v }),
    ]
}
