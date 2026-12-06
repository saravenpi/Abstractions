//! The Bevy side of a hide: its skinned mesh, the inverse bind poses of its joints, and the box each
//! part keeps for the hits once its own mesh is gone.

use bevy::asset::RenderAssetUsages;
use bevy::camera::primitives::Aabb;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use super::lay::Lay;
use crate::life::body::hide::Hide;
use crate::life::body::shape::geometry;
use crate::life::body::{Part, frames};

/// Returns the skinned mesh of `hide`: points, normals and colours with alpha 1 in the body frame at
/// rest, four joints per point and the bounds of each joint, or nothing for a hide with no joint.
/// Its two coordinate sets hold where each point sits in the pattern of its covering by `lay`,
/// which the hide material draws its surface from; they are no place in a texture.
/// It stays in the main world too, where the bounds of a skinned mesh are read every frame.
pub fn skin_mesh(hide: Hide, lay: &Lay) -> Option<Mesh> {
    let points: Vec<[f32; 3]> = hide.points.iter().map(|p| p.to_array()).collect();
    let normals: Vec<[f32; 3]> = hide.normals.iter().map(|n| n.to_array()).collect();
    let grey = [0.5; 3];
    let colours: Vec<[f32; 4]> = (0..points.len())
        .map(|i| hide.colours.get(i).unwrap_or(&grey))
        .map(|c| [c[0], c[1], c[2], 1.0])
        .collect();
    let (first, second) = lay.coords(&hide);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, first)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, second)
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(hide.joints),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, hide.weights)
    .with_inserted_indices(Indices::U32(hide.corners))
    .with_generated_skinned_mesh_bounds()
    .ok()
}

/// Returns the inverse bind pose of every part of `parts`: the inverse of where the part sits in the
/// body frame at rest, which is the frame the hide is grown in. A part posed at rest leaves the
/// points it carries where they were grown.
pub fn binds(parts: &[Part]) -> Vec<Mat4> {
    frames(parts)
        .into_iter()
        .map(|(at, turn)| Mat4::from_rotation_translation(turn, at).inverse())
        .collect()
}

/// Returns the box of the plain shape of `part` in its own frame, which the hits read once the hide
/// draws the part.
pub fn bounds(part: &Part) -> Aabb {
    let soup = geometry(part);
    let corners = soup.faces.iter().flat_map(|f| f.corners);
    let (low, high) = corners.fold((Vec3::MAX, Vec3::MIN), |(l, h), c| (l.min(c), h.max(c)));
    match low.cmple(high).all() {
        true => Aabb::from_min_max(low, high),
        false => Aabb::from_min_max(Vec3::ZERO, Vec3::ZERO),
    }
}
