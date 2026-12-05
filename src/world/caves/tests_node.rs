//! The mineral nodes of a cave are closed to the eye and keep their facets: every face of a crystal or
//! an ore lump faces out of its spire, wound so the side the camera sees is the side drawn, each face
//! shows its own share of the glow, and the glow of the material stays under the tone of the mineral.

use bevy::mesh::{Mesh, VertexAttributeValues};
use bevy::prelude::*;

use super::node::{build_node_mesh, ramp, ramp_u, shade};
use super::props::{CRYSTAL_GLOW, ORE_LIFT, crystal, node_look};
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

/// Returns the place on the grey ramp of each corner of `mesh`.
fn places(mesh: &Mesh) -> Vec<f32> {
    match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
        Some(VertexAttributeValues::Float32x2(uv)) => uv.iter().map(|at| at[0]).collect(),
        _ => Vec::new(),
    }
}

/// Every face of a node shows the share of the glow its own slope gives, and the faces of one spire
/// differ: the darkest shows under six tenths of the brightest, so a glowing crystal is not one flat
/// colour.
#[test]
fn every_node_face_glows_by_its_own_slope() {
    for mineral in [Mineral::Amethyst, Mineral::Ironstone] {
        let mesh = build_node_mesh(mineral, 7);
        let ((_, norm), at) = (corners(&mesh), places(&mesh));
        assert_eq!(
            at.len(),
            norm.len(),
            "{mineral:?}: a corner without a place"
        );
        for (spire, (norm, at)) in norm.chunks(15).zip(at.chunks(15)).enumerate() {
            for (n, u) in norm.iter().zip(at) {
                assert!((n.length() - 1.0).abs() < 1e-4, "{mineral:?}: normal {n}");
                assert!(
                    (u - ramp_u(shade(*n))).abs() < 1e-6,
                    "{mineral:?}: place {u}"
                );
            }
            let most = at.iter().copied().fold(f32::MIN, f32::max);
            let least = at.iter().copied().fold(f32::MAX, f32::min);
            assert!(
                least < 0.6 * most,
                "{mineral:?} spire {spire}: glow from {least} to {most}"
            );
        }
    }
}

/// The grey ramp holds each share of the glow at the place the mesh names for it.
#[test]
fn the_ramp_holds_each_share_at_its_place() {
    let data = ramp().data.unwrap_or_default();
    assert_eq!(data.len(), 256 * 4);
    for share in [0.0, 0.15, 0.5, 1.0_f32] {
        let texel = (ramp_u(share) * 256.0) as usize;
        let held = f32::from(data[texel * 4]) / 255.0;
        assert!((held - share).abs() < 1.0 / 255.0, "{share} held as {held}");
    }
}

/// The material of every node is lit and drawn in the colours of its mesh, and its glow adds to the
/// shading: scaled face by face by the grey ramp, never over the tone of the mineral, and for an ore
/// a faint lift only.
#[test]
fn node_glow_stays_under_the_tone() {
    for mineral in Mineral::ALL {
        let (look, tone) = (node_look(mineral), mineral.linear());
        assert!(!look.unlit, "{mineral:?} is unlit");
        assert_eq!(look.base_color, Color::WHITE);
        assert!(
            look.emissive_texture.is_some(),
            "{mineral:?}: one flat glow"
        );
        let most = if crystal(mineral) {
            CRYSTAL_GLOW
        } else {
            ORE_LIFT
        };
        assert!(most <= if crystal(mineral) { 1.0 } else { 0.1 });
        let glow = [look.emissive.red, look.emissive.green, look.emissive.blue];
        for (glow, tone) in glow.into_iter().zip(tone) {
            assert!(
                glow <= tone * most + 1e-6,
                "{mineral:?}: glow {glow} over {tone}"
            );
        }
    }
}
