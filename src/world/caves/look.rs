//! How the rock of a cave draws: with the ground material of the surface, its photographed rock laid in
//! three directions, the floors strewn with scree, and lit by the lights of the cave alone. The shell is
//! built flat, a vertex for each corner of each triangle; here each corner takes the mean normal of the
//! faces that meet at it and bend less than [`CREASE`] from its own, so the walls read as smooth rock as
//! the ground does, and the rocks on them keep their edges.

use std::collections::HashMap;

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::tune::{CREASE, SCREE, SCREE_FLOOR};
use crate::world::ground::shelter::BURIED;
use crate::world::ground::{ATTRIBUTE_SHELTER, ATTRIBUTE_STRATA};

/// Returns the positions of `mesh`, or none when it has none.
fn positions(mesh: &Mesh) -> Vec<Vec3> {
    match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(found)) => {
            found.iter().copied().map(Vec3::from).collect()
        }
        _ => Vec::new(),
    }
}

/// Returns the normal of each corner of the flat triangle list `corners`, three per triangle: the sum of
/// the faces at the same place that bend less than [`CREASE`] from the face of the corner, each weighed
/// by its area.
pub fn smooth_normals(corners: &[Vec3]) -> Vec<[f32; 3]> {
    let faces: Vec<Vec3> = corners
        .as_chunks::<3>()
        .0
        .iter()
        .map(|[a, b, c]| (*b - *a).cross(*c - *a))
        .collect();
    let mut meet: HashMap<[u32; 3], Vec<usize>> = HashMap::new();
    for (k, p) in corners.iter().enumerate() {
        meet.entry(p.to_array().map(f32::to_bits))
            .or_default()
            .push(k / 3);
    }
    let bend = CREASE.to_radians().cos();
    corners
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let own = faces[k / 3].normalize_or_zero();
            let near = &meet[&p.to_array().map(f32::to_bits)];
            let sum: Vec3 = near
                .iter()
                .map(|t| faces[*t])
                .filter(|face| face.normalize_or_zero().dot(own) >= bend)
                .sum();
            sum.normalize_or(own).to_array()
        })
        .collect()
}

/// Returns the shares of ground material of a vertex of rock whose normal is `normal`: bare rock, and on
/// a floor facing up past [`SCREE_FLOOR`] up to [`SCREE`] of scree.
pub fn strata(normal: Vec3) -> [f32; 4] {
    let (low, high) = SCREE_FLOOR;
    let scree = SCREE * ((normal.y - low) / (high - low)).clamp(0.0, 1.0);
    [1.0 - scree, scree, 0.0, 0.0]
}

/// Gives `mesh`, one vertex for each of `normals`, the shares of ground material and the share of sky of
/// rock under the ground, [`BURIED`], which the ground material reads.
pub fn bury(mesh: &mut Mesh, normals: &[[f32; 3]]) {
    let shares: Vec<[f32; 4]> = normals.iter().map(|n| strata(Vec3::from(*n))).collect();
    mesh.insert_attribute(ATTRIBUTE_STRATA, shares);
    mesh.insert_attribute(ATTRIBUTE_SHELTER, vec![BURIED; normals.len()]);
}

/// Returns the shell mesh `mesh`, a flat triangle list, dressed for the ground material: smooth normals
/// that keep the creases, and the attributes of rock under the ground.
pub fn dress(mut mesh: Mesh) -> Mesh {
    let normals = smooth_normals(&positions(&mesh));
    bury(&mut mesh, &normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh
}
