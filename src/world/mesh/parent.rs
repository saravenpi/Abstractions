//! The shape the parent of a terrain mesh draws it with, carried in plain vertex attributes: where each
//! vertex lies, its normal and its colour at morph factor 1. The vertex stages of the ground mix them with
//! the vertex's own by the factor the `MeshTag` of the mesh holds, see `world/ground/look.rs`. A mesh with
//! no parent carries none of them.

use bevy::prelude::*;

use crate::world::ground::{
    ATTRIBUTE_PARENT_COLOUR, ATTRIBUTE_PARENT_NORMAL, ATTRIBUTE_PARENT_POSITION,
};

/// Where the parent draws one vertex, the normal it gives it there and its colour.
pub(super) type Parent = (Vec3, Vec3, [f32; 4]);

/// Gives `mesh` the parent shape of every vertex, in the order of its vertices.
pub(super) fn give(mesh: &mut Mesh, shape: impl Iterator<Item = Parent>) {
    let (mut at, mut normal, mut colour) = (Vec::new(), Vec::new(), Vec::new());
    for (a, n, c) in shape {
        at.push(a.to_array());
        normal.push(n.to_array());
        colour.push(c);
    }
    mesh.insert_attribute(ATTRIBUTE_PARENT_POSITION, at);
    mesh.insert_attribute(ATTRIBUTE_PARENT_NORMAL, normal);
    mesh.insert_attribute(ATTRIBUTE_PARENT_COLOUR, colour);
}

/// Returns the farthest in metres the parent shape of `mesh` moves a vertex, what its box must grow by to
/// hold it at every factor, or nothing for a mesh with no parent shape.
pub fn parent_reach(mesh: &Mesh) -> Option<f32> {
    let parent = mesh.attribute(ATTRIBUTE_PARENT_POSITION)?.as_float3()?;
    let own = mesh.attribute(Mesh::ATTRIBUTE_POSITION)?.as_float3()?;
    let moves = own.iter().zip(parent);
    Some(
        moves
            .map(|(a, b)| Vec3::from(*a).distance(Vec3::from(*b)))
            .fold(0.0, f32::max),
    )
}
