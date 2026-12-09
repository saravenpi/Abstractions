//! The mesh of a comet nucleus: the craggy icy body of the rocks, with its albedo patched dark and
//! bright, as dust and bare ice show on a real nucleus.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::rocks::shape;
use super::tune::{NUCLEUS_PATCH, NUCLEUS_SEED};
use crate::universe::hash::{self, Rng};

/// Returns the nucleus mesh with each vertex's colour: the rock's ambient occlusion times a patch
/// of albedo drawn from the vertex index, so one mottling holds for every comet.
pub fn mesh() -> Mesh {
    let mut mesh = shape::nucleus();
    let shaded: Vec<[f32; 4]> = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(VertexAttributeValues::Float32x4(occlusion)) => occlusion
            .iter()
            .enumerate()
            .map(|(index, colour)| patch(index, *colour))
            .collect(),
        _ => Vec::new(),
    };
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, shaded);
    mesh
}

/// Returns `colour` at vertex `index` times its albedo patch, which lies within [`NUCLEUS_PATCH`]
/// of the mean either way.
fn patch(index: usize, [red, green, blue, alpha]: [f32; 4]) -> [f32; 4] {
    let draw = Rng::new(hash::child(NUCLEUS_SEED, index as u64)).unit() as f32;
    let scale = 1.0 + NUCLEUS_PATCH * (2.0 * draw - 1.0);
    [red * scale, green * scale, blue * scale, alpha]
}
