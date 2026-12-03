//! The mineral nodes of a cave are closed to the eye: every face of a crystal or an ore lump faces out
//! of its spire, wound so the side the camera sees is the side drawn.

use bevy::mesh::{Mesh, VertexAttributeValues};
use bevy::prelude::*;

use super::props::build_node_mesh;
use crate::world::rocks::Mineral;

/// Returns the positions and normals of `mesh`.
fn corners(mesh: &Mesh) -> (Vec<Vec3>, Vec<Vec3>) {
    let read = |id| match mesh.attribute(id) {
        Some(VertexAttributeValues::Float32x3(v)) => {
            v.iter().map(|p| Vec3::from_array(*p)).collect()
        }
        _ => Vec::new(),
    };
    (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL))
}

/// Every face of a crystal and of an ore lump is wound counter-clockwise seen from outside its spire,
/// and its normal agrees: a culled face is then always one turned away, never one in front.
#[test]
fn every_node_face_faces_out_of_its_spire() {
    for mineral in [Mineral::Amethyst, Mineral::Ironstone] {
        let (pos, norm) = corners(&build_node_mesh(mineral, 7));
        assert_eq!(pos.len(), 5 * 15);
        for (spire, (pos, norm)) in pos.chunks(15).zip(norm.chunks(15)).enumerate() {
            let middle = spire_middle(pos);
            for (face, (tri, n)) in pos.chunks(3).zip(norm.chunks(3)).enumerate() {
                let wound = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                let centre = (tri[0] + tri[1] + tri[2]) / 3.0;
                assert!(
                    wound.dot(n[0]) > 0.0,
                    "{mineral:?} spire {spire} face {face}: normal against its winding"
                );
                assert!(
                    wound.dot(centre - middle) > 0.0,
                    "{mineral:?} spire {spire} face {face}: faces into its spire"
                );
            }
        }
    }
}

/// Returns the middle of a spire's 15 corners.
fn spire_middle(pos: &[Vec3]) -> Vec3 {
    pos.iter().copied().sum::<Vec3>() / pos.len() as f32
}
