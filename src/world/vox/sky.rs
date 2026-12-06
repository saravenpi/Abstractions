//! The share of the sky dug ground sees, written in its mesh as the terrain carries it, see
//! `ground/shelter.rs`: the ground shader swaps the part of the sky a pit hides for the light its walls
//! send, so a pit floor in shade reads as lit soil and not as the blue of the open sky.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::grid::Field;
use super::tune::CELL;
use crate::world::ground::ATTRIBUTE_SHELTER;
use crate::world::ground::shelter::open_sky;

/// Cells a wall is looked for along each way from a vertex, past which the ground counts as open: 16 m.
const REACH: i32 = 32;

/// Returns the share of the sky ground at `cells` of `field` sees, from 0 to 1. Ground under the ground
/// the region starts from lies in a pit: along x and along z, the first solid point met one cell over it
/// on each side is a rim, as high over it as it lies under that ground. The share is the mean of the two
/// lines. The undug top, and ground no wall stands near, sees the whole sky.
pub fn sky(field: &dyn Field, cells: Vec3) -> f32 {
    let depth = field.floor(cells.x, cells.z) - cells.y;
    if depth <= 0.0 {
        return 1.0;
    }
    let from = (cells + Vec3::Y).round().as_ivec3();
    let run = |way: IVec3| {
        let wall = (1..=REACH).find(|k| field.point(from + way * *k).0 < 0);
        wall.unwrap_or(REACH) as f32 * CELL
    };
    let across = |way: IVec3| open_sky(depth * CELL, run(way), run(-way));
    0.5 * (across(IVec3::X) + across(IVec3::Z))
}

/// Writes in the `ATTRIBUTE_SHELTER` of `mesh` the share of the sky of its first vertices, which lie at
/// `cells` of `field`. The vertices past them, the skirt under the seam, keep the whole sky. A mesh
/// without the attribute is left as it is.
pub fn shelter(mesh: &mut Mesh, field: &dyn Field, cells: &[Vec3]) {
    let Some(VertexAttributeValues::Float32(shares)) = mesh.attribute_mut(ATTRIBUTE_SHELTER) else {
        return;
    };
    for (share, at) in shares.iter_mut().zip(cells) {
        *share = sky(field, *at);
    }
}
