//! The mineral nodes of a cave keep their facets and their colours: every face shows its own share of the
//! glow, its crystals take the colour of the mineral and its lump the grey of the host rock, the glow of the
//! material stays under the tone of the mineral, and its finish is the one of the mineral.

use bevy::mesh::{Mesh, VertexAttributeValues};
use bevy::prelude::*;

use super::node::{node_mesh, ramp, ramp_u, shade};
use super::props::{CRYSTAL_GLOW, ORE_LIFT, crystal, node_look};
use crate::world::ground::ATTRIBUTE_STONE;
use crate::world::rocks::Mineral;

/// Returns the normals of `mesh`.
fn normals(mesh: &Mesh) -> Vec<Vec3> {
    match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
        Some(VertexAttributeValues::Float32x3(v)) => {
            v.iter().map(|p| Vec3::from_array(*p)).collect()
        }
        _ => Vec::new(),
    }
}

/// Returns the place on the grey ramp of each corner of `mesh`.
fn places(mesh: &Mesh) -> Vec<f32> {
    match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
        Some(VertexAttributeValues::Float32x2(uv)) => uv.iter().map(|at| at[0]).collect(),
        _ => Vec::new(),
    }
}

/// Every face of a node shows the share of the glow its own slope gives, and its faces differ: the darkest
/// shows under six tenths of the brightest, so a glowing crystal is not one flat colour.
#[test]
fn every_node_face_glows_by_its_own_slope() {
    for mineral in [Mineral::Amethyst, Mineral::Ironstone, Mineral::Galena] {
        let mesh = node_mesh(mineral, 0, true);
        let (norm, at) = (normals(&mesh), places(&mesh));
        assert_eq!(
            at.len(),
            norm.len(),
            "{mineral:?}: a corner without a place"
        );
        for (n, u) in norm.iter().zip(&at) {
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
            "{mineral:?}: glow from {least} to {most}"
        );
    }
}

/// The crystals of a node take the colour of its mineral, within the shading of a face, and its lump the
/// dark grey of the host rock.
#[test]
fn a_node_wears_the_colour_of_its_mineral() {
    for mineral in Mineral::ALL {
        let mesh = node_mesh(mineral, 0, true);
        let (
            Some(VertexAttributeValues::Float32x4(colours)),
            Some(VertexAttributeValues::Unorm8x4(marks)),
        ) = (
            mesh.attribute(Mesh::ATTRIBUTE_COLOR),
            mesh.attribute(ATTRIBUTE_STONE),
        )
        else {
            panic!("{mineral:?}: a node carries colours and marks");
        };
        let tone = Vec3::from_array(mineral.linear());
        for (colour, mark) in colours.iter().zip(marks) {
            let got = Vec3::new(colour[0], colour[1], colour[2]);
            if mark[1] == 255 {
                let off = (got - tone * 0.8).abs().max_element();
                assert!(
                    off < 0.12 + 0.3 * tone.max_element(),
                    "{mineral:?}: crystal {got} for {tone}"
                );
            } else {
                assert!(got.max_element() < 0.1, "{mineral:?}: host rock {got}");
            }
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

/// The material of every node is lit and drawn in the colours of its mesh with the finish of its mineral,
/// and its glow adds to the shading: scaled face by face by the grey ramp, never over the tone of the
/// mineral, and for an ore a faint lift only.
#[test]
fn node_glow_stays_under_the_tone() {
    for mineral in Mineral::ALL {
        let (look, tone) = (node_look(mineral).base, mineral.linear());
        assert!(!look.unlit, "{mineral:?} is unlit");
        assert_eq!(look.base_color, Color::WHITE);
        assert!(
            look.emissive_texture.is_some(),
            "{mineral:?}: one flat glow"
        );
        assert_eq!(look.metallic, mineral.look().metallic, "{mineral:?}");
        assert_eq!(
            look.perceptual_roughness,
            mineral.look().roughness,
            "{mineral:?}"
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
