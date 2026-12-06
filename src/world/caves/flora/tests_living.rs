//! Tests of the living flora of a cave: a giant fungus and a clump of roots are many fine faces, every
//! strand of a clump hangs down and sags, and no face of either is a sliver of no area.

use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::prelude::*;

use super::clump::{clump, strands};
use super::lathe::Part;
use super::shroom::cluster;
use super::skin::{Paint, Skin};
use super::stem::cluster_mesh;
use super::strand::tube;
use super::tune::STRAND_STEP;
use crate::universe::hash::Rng;

/// The linear colours of the test flora.
const TONES: [[f32; 3]; 2] = [[0.18, 0.9, 0.7], [0.3, 0.95, 0.5]];

/// Returns the corners of `mesh` and its triangles, three corners each.
fn faces(mesh: &Mesh) -> (Vec<Vec3>, Vec<[usize; 3]>) {
    let Some(VertexAttributeValues::Float32x3(found)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no positions");
    };
    let Some(Indices::U32(indices)) = mesh.indices() else {
        panic!("no indices");
    };
    let corners = found.iter().copied().map(Vec3::from).collect();
    let tris = indices.as_chunks::<3>().0.iter();
    (
        corners,
        tris.map(|t| [0, 1, 2].map(|k| t[k] as usize)).collect(),
    )
}

/// Returns the mesh of the clump of roots hanging 2 m from `top`, drawn from `seed`, with glow-worms.
fn hanging(top: Vec3, seed: u64) -> Mesh {
    let mut skin = Skin::around(Vec3::ZERO);
    clump(&mut skin, (top, 2.0, seed), TONES, true);
    skin.mesh()
}

/// A giant fungus is lathed fine, well over a thousand corners for one alone, and a clump of roots is
/// several strands of a dozen rings or more, with leaves and threads.
#[test]
fn living_flora_is_many_fine_faces() {
    let giant = cluster(Vec3::ZERO, (1.5, 0.9));
    assert!(
        faces(&cluster_mesh(&giant[..1], [0.8, 0.4, 0.1, 1.0]))
            .0
            .len()
            >= 1200
    );
    let mut rng = Rng::new(7);
    let grown = strands(Vec3::ZERO, 2.0, &mut rng);
    assert!(grown.len() >= 3, "{} strands", grown.len());
    let mut skin = Skin::around(Vec3::ZERO);
    let paint = Paint {
        tone: TONES[0],
        part: Part::Bark,
        phase: 0.0,
    };
    for strand in &grown {
        assert!(tube(&mut skin, strand, paint, STRAND_STEP.1) >= 12);
    }
    assert!(faces(&hanging(Vec3::ZERO, 7)).0.len() > 400);
}

/// Every strand of a clump falls the further down it goes, ends well under its crack, and sags off the
/// straight line from its crack to its tip.
#[test]
fn strands_hang_down_with_a_sag() {
    for seed in 0..20 {
        let top = Vec3::new(seed as f32, 4.0, -2.0);
        for strand in strands(top, 2.0, &mut Rng::new(seed)) {
            let points: Vec<Vec3> = (0..=20).map(|k| strand.at(k as f32 / 20.0)).collect();
            assert!(points.windows(2).all(|w| w[1].y < w[0].y));
            let tip = points[20];
            assert!(tip.y < top.y - 0.4, "tip at {tip}");
            let chord = (tip - top).normalize();
            let off = points[10] - top;
            let sag = (off - chord * off.dot(chord)).length();
            assert!(sag > 0.01 * strand.len, "sag {sag} of {}", strand.len);
        }
    }
}

/// No triangle of a cluster of fungi or of a clump of roots is a sliver of no area.
#[test]
fn no_living_triangle_is_degenerate() {
    let feet = (0..6).map(|k| Vec3::new(k as f32 * 3.1, 0.0, k as f32 * -1.7));
    let meshes = feet
        .clone()
        .map(|at| cluster_mesh(&cluster(at, (1.5, 0.9)), [0.8, 0.4, 0.1, 1.0]))
        .chain(feet.map(|at| hanging(at, at.x.to_bits() as u64)));
    for mesh in meshes {
        let (corners, tris) = faces(&mesh);
        for [a, b, c] in tris {
            let area = (corners[b] - corners[a])
                .cross(corners[c] - corners[a])
                .length()
                * 0.5;
            assert!(area > 1e-8, "a sliver at {}", corners[a]);
        }
    }
}
