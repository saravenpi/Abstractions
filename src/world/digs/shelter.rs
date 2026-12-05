//! The share of the sky the vertices of a dug chunk see, written in the mesh for the ground shader.
//!
//! A pit floor sees only part of the sky; the rest is its own walls. The ground shader swaps that part of
//! the sky light for the light the walls send, so a floor in shade reads as lit soil and not as the blue
//! of the open sky. Each crater is read as the bowl it digs, as deep at its centre as all the craters there
//! dig together, and a vertex keeps the least share of sky any of them leaves it.

use bevy::math::DVec3;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::DigStamp;
use super::map::sample_stamps;
use crate::world::ground::ATTRIBUTE_SHELTER;
use crate::world::ground::shelter::crater_sky;
use crate::world::mesh::Frame;

/// Returns the unit direction from the planet centre to the centre of `stamp`.
fn centre(stamp: &DigStamp) -> DVec3 {
    DVec3::from_array(stamp.dir).normalize_or(DVec3::Y)
}

/// Returns the share of the sky ground at the unit direction `dir` sees among `craters`, each a stamp and the
/// depth dug at its centre: the least share any one of them leaves it, 1 outside them all.
fn sky_at(craters: &[(&DigStamp, f32)], dir: DVec3, globe_radius: f64) -> f32 {
    craters.iter().fold(1.0, |least, (stamp, depth)| {
        let distance = (dir.distance(centre(stamp)) * globe_radius) as f32;
        least.min(crater_sky(distance, stamp.radius, *depth))
    })
}

/// Writes in the `ATTRIBUTE_SHELTER` of `mesh`, drawn in `frame`, the share of the sky each vertex sees
/// among the craters `stamps` near it. A mesh without the attribute is left as it is.
pub(super) fn apply_shelter(
    mesh: &mut Mesh,
    stamps: &[&DigStamp],
    frame: &Frame,
    globe_radius: f64,
) {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };
    let dirs: Vec<DVec3> = at
        .iter()
        .map(|p| {
            (frame.origin + frame.rot * Vec3::from_array(*p).as_dvec3()).normalize_or(DVec3::Y)
        })
        .collect();
    let craters: Vec<(&DigStamp, f32)> = stamps
        .iter()
        .map(|stamp| {
            (
                *stamp,
                sample_stamps(stamps.iter().copied(), centre(stamp), globe_radius),
            )
        })
        .collect();
    let Some(VertexAttributeValues::Float32(shares)) = mesh.attribute_mut(ATTRIBUTE_SHELTER) else {
        return;
    };
    for (share, dir) in shares.iter_mut().zip(&dirs) {
        *share = sky_at(&craters, *dir, globe_radius);
    }
}
