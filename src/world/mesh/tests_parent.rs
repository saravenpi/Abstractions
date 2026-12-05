//! Tests of the parent shape a terrain mesh carries in plain vertex attributes: a detail chunk that morphs
//! from a coarser grid is drawn at factor 1 as that grid draws its ground, it keeps its turf, and no
//! terrain mesh of any layout has a Bevy morph target, whose storage buffer grew with the terrain until it
//! passed the binding limit of the device.

use bevy::mesh::{MeshVertexAttribute, VertexAttributeValues};
use bevy::prelude::*;

use super::smooth::{SmoothMesh, TERRAIN, Vertex};
use super::*;
use crate::world::ground::{
    ATTRIBUTE_PARENT_COLOUR, ATTRIBUTE_PARENT_NORMAL, ATTRIBUTE_PARENT_POSITION,
};

/// The parent shape of a mesh read back: where the parent draws each vertex, its normal and its colour.
pub(super) struct Parents {
    /// The position of every vertex at factor 1, in the frame of the mesh.
    pub(super) at: Vec<Vec3>,
    /// The normal of every vertex at factor 1.
    pub(super) normal: Vec<Vec3>,
    /// The colour of every vertex at factor 1.
    pub(super) colour: Vec<Vec4>,
}

impl Parents {
    /// Reads the parent shape of `mesh`, or nothing when it has none.
    pub(super) fn of(mesh: &Mesh) -> Option<Self> {
        let threes = |attribute: MeshVertexAttribute| -> Option<Vec<Vec3>> {
            let values = mesh.attribute(attribute)?.as_float3()?;
            Some(values.iter().map(|p| Vec3::from(*p)).collect())
        };
        let colour = match mesh.attribute(ATTRIBUTE_PARENT_COLOUR)? {
            VertexAttributeValues::Float32x4(c) => c.iter().map(|c| Vec4::from(*c)).collect(),
            _ => panic!("the parent colour has four floats"),
        };
        Some(Self {
            at: threes(ATTRIBUTE_PARENT_POSITION)?,
            normal: threes(ATTRIBUTE_PARENT_NORMAL)?,
            colour,
        })
    }
}

/// Returns a grid of `cells` by `cells` over the square from the origin to 2 m, at `height(x, z)`, with
/// the colour `[x / 2, z / 2, 0.5]` and the turf `turf(x, z)` at each vertex. The diagonal of every cell
/// runs the same way at every size, so each cell of a finer grid lies inside one triangle of a coarser.
fn sheet(
    cells: usize,
    height: fn(f32, f32) -> f32,
    turf: fn(f32, f32) -> Option<[f32; 3]>,
) -> Mesh {
    let mut mesh = SmoothMesh::default();
    let size = 2.0 / cells as f32;
    for (i, j) in (0..=cells).flat_map(|i| (0..=cells).map(move |j| (i, j))) {
        let (x, z) = (i as f32 * size, j as f32 * size);
        mesh.push(Vertex {
            at: Vec3::new(x, height(x, z), z),
            normal: Vec3::Y,
            colour: [x / 2.0, z / 2.0, 0.5, TERRAIN],
            strata: [0.0; 4],
            turf: turf(x, z),
            toward: None,
        });
    }
    let at = |i: usize, j: usize| (i * (cells + 1) + j) as u32;
    for (i, j) in (0..cells).flat_map(|i| (0..cells).map(move |j| (i, j))) {
        mesh.tri([at(i, j), at(i + 1, j), at(i, j + 1)]);
        mesh.tri([at(i + 1, j + 1), at(i, j + 1), at(i + 1, j)]);
    }
    mesh.into_mesh()
}

/// Returns the uv set `attribute` of `mesh`, or nothing.
fn uvs(mesh: &Mesh, attribute: MeshVertexAttribute) -> Option<Vec<[f32; 2]>> {
    match mesh.attribute(attribute) {
        Some(VertexAttributeValues::Float32x2(uvs)) => Some(uvs.clone()),
        _ => None,
    }
}

/// Asserts that every vertex of `fine` is drawn by `parents` on the plane `y = x` straight over where it
/// lies, facing up, with the colour `[x / 2, z / 2, 0.5]` the coarser grid blends there.
fn assert_on_tilt(fine: &Mesh, parents: &Parents) {
    let own = fine
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|a| a.as_float3());
    let own = own.expect("positions");
    assert_eq!(parents.at.len(), own.len());
    for (v, p) in own.iter().map(|p| Vec3::from(*p)).enumerate() {
        let at = parents.at[v];
        assert!(
            at.distance(Vec3::new(p.x, p.x, p.z)) < 1e-5,
            "vertex {v} at {at}"
        );
        assert!(
            parents.normal[v].distance(Vec3::Y) < 1e-5,
            "normal of vertex {v}"
        );
        let colour = Vec4::new(p.x / 2.0, p.z / 2.0, 0.5, TERRAIN);
        let off = (parents.colour[v] - colour).abs().max_element();
        assert!(off < 1e-5, "colour of vertex {v}");
    }
}

/// A flat turfed chunk on a 1 m grid that morphs to a 2 m grid tilted to `y = x` takes at factor 1 the
/// tilted surface under each of its vertices, straight up from where it lies, the normal and the colour
/// that grid blends there, and keeps its own turf. Its box grows by the farthest move, 2 m.
#[test]
fn a_chunk_at_factor_1_is_drawn_as_the_coarser_grid() {
    let fine = sheet(2, |_, _| 0.0, |x, z| Some([x, z, 0.5]));
    let coarse = sheet(1, |x, _| x, |_, _| None);
    let morphing =
        morph_toward(&fine, &coarse).expect("both meshes have positions, normals and colours");
    assert!(morphing.morph_targets().is_none(), "a Bevy morph target");
    let parents = Parents::of(&morphing).expect("the chunk has a parent shape");
    assert_on_tilt(&fine, &parents);
    for attribute in [Mesh::ATTRIBUTE_UV_0, Mesh::ATTRIBUTE_UV_1] {
        assert_eq!(uvs(&morphing, attribute), uvs(&fine, attribute));
    }
    let reach = parent_reach(&morphing).expect("the chunk has a parent shape");
    assert!((reach - 2.0).abs() < 1e-5, "reach {reach}");
    assert!(parent_reach(&fine).is_none());
}

/// No warm-up sample has a Bevy morph target, whatever its layout. Only the samples that morph carry the
/// parent shape, and only the turfed ones the uv sets.
#[test]
fn no_warm_up_sample_has_a_morph_target() {
    let [plain, turfed, morphing, blending] = warm_samples();
    let parent = [
        ATTRIBUTE_PARENT_POSITION,
        ATTRIBUTE_PARENT_NORMAL,
        ATTRIBUTE_PARENT_COLOUR,
    ];
    for (mesh, morphs, turf) in [
        (&plain, false, false),
        (&turfed, false, true),
        (&morphing, true, false),
        (&blending, true, true),
    ] {
        assert!(mesh.morph_targets().is_none());
        assert_eq!(parent_reach(mesh).is_some(), morphs);
        assert!(parent.iter().all(|a| mesh.contains_attribute(*a) == morphs));
        assert_eq!(uvs(mesh, Mesh::ATTRIBUTE_UV_1).is_some(), turf);
    }
}

/// No detail chunk has a Bevy morph target, at any level or between two levels; only one between two
/// levels has a parent shape.
#[test]
fn no_chunk_mesh_has_a_morph_target() {
    let terrain = Terrain::new(9);
    let full = chunk_heights(&terrain, IVec2::ZERO, 1);
    let level = |lod: Lod| chunk_mesh(&terrain, IVec2::ZERO, &subsample(&full, lod.stride()), lod);
    let [near, mid, far] = [Lod::Near, Lod::Mid, Lod::Far].map(level);
    for mesh in [&near, &mid, &far] {
        assert!(mesh.morph_targets().is_none());
        assert!(parent_reach(mesh).is_none());
    }
    for (fine, coarse) in [(&near, &mid), (&mid, &far)] {
        let blend = morph_toward(fine, coarse).expect("chunk meshes have colours");
        assert!(blend.morph_targets().is_none());
        assert!(parent_reach(&blend).is_some());
    }
}
