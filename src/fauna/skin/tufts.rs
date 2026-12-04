//! The shells of the fur of a hide: copies of the furred skin lifted along its normals, layer over
//! layer up to the length of the fur, which the tuft material cuts into locks. Seen from the side
//! the locks stand out of the body, so a furred animal has a ragged outline and not a smooth one.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use super::lay::Lay;
use super::tune::SHELLS;
use crate::life::body::hide::Hide;

/// Returns the share of the length of the fur at which shell `layer` of [`SHELLS`] lies, the
/// lowest being 0: from just over the skin to the tips.
pub fn height(layer: usize) -> f32 {
    (layer + 1) as f32 / SHELLS as f32
}

/// Returns the points of the shells of `hide`, shell after shell: each point of the hide lifted
/// along its normal by the share of its fur by `lay` that the shell lies at.
fn lifted(hide: &Hide, lay: &Lay) -> Vec<[f32; 3]> {
    let count = hide.points.len();
    let piles: Vec<f32> = (0..count)
        .map(|i| lay.pile(hide.normals[i], &hide.joints[i], &hide.weights[i]))
        .collect();
    let shells = (0..SHELLS).flat_map(|layer| {
        let points = hide.points.iter().zip(&hide.normals).zip(&piles);
        points.map(move |((&at, &normal), &pile)| (at + normal * pile * height(layer)).to_array())
    });
    shells.collect()
}

/// Returns the colours of the shells of `hide`, shell after shell: the colour of each point of the
/// hide, with the height of the shell as its alpha, which the tuft material reads to cut it.
fn tinted(hide: &Hide) -> Vec<[f32; 4]> {
    let grey = [0.5; 3];
    let shells = (0..SHELLS).flat_map(|layer| {
        let colours =
            (0..hide.points.len()).map(move |i| hide.colours.get(i).copied().unwrap_or(grey));
        colours.map(move |c| [c[0], c[1], c[2], height(layer)])
    });
    shells.collect()
}

/// Returns the skinned mesh of the shells of the fur of `hide`, [`SHELLS`] of them, each a copy of
/// the hide with its normals, its joints and its place in the pattern by `lay`; nothing for a hide
/// with no point or no joint.
pub fn tuft_mesh(hide: &Hide, lay: &Lay) -> Option<Mesh> {
    let count = hide.points.len() as u32;
    if count == 0 {
        return None;
    }
    let normals: Vec<[f32; 3]> = hide.normals.iter().map(|n| n.to_array()).collect();
    let (first, second) = lay.coords(hide);
    let shells = 0..SHELLS as u32;
    let corners = shells.flat_map(|layer| hide.corners.iter().map(move |c| c + layer * count));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, lifted(hide, lay))
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals.repeat(SHELLS))
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, tinted(hide))
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, first.repeat(SHELLS))
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, second.repeat(SHELLS))
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(hide.joints.repeat(SHELLS)),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, hide.weights.repeat(SHELLS))
    .with_inserted_indices(Indices::U32(corners.collect()))
    .with_generated_skinned_mesh_bounds()
    .ok()
}
