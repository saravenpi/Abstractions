//! The shadows the other bodies of a system cast on one body: the nearest ones that stand between
//! it and its star and reach it. `bodies.wesl` works out the share of the star each point of the
//! body loses to them, so a shadow lies where it falls and does not darken the whole globe.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::super::tune::OCCLUDERS;

/// Returns the shadows that the bodies `others`, each given by its centre in metres from the star
/// and its radius in metres, cast on the body of radius `radius` metres at `pos` from the star. Only
/// a body that stands between the body and its star, close enough for its shadow to reach the
/// body, casts one. The nearest come first, at most [`OCCLUDERS`]. Each shadow is the centre of its
/// body in render axes from the body, in radii of the body, and in w its radius in the same radii.
/// A slot with no shadow holds zero.
pub fn of(
    (pos, radius): (DVec3, f64),
    others: impl Iterator<Item = (DVec3, f64)>,
    to_render: DQuat,
) -> [Vec4; OCCLUDERS] {
    let sun = (-pos).normalize_or(DVec3::X);
    let mut found: Vec<(f64, DVec3, f64)> = others
        .filter_map(|(centre, size)| {
            let rel = centre - pos;
            let along = rel.dot(sun);
            let apart = (rel - sun * along).length();
            (along > 0.0 && apart < radius + size).then_some((rel.length(), rel, size))
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = [Vec4::ZERO; OCCLUDERS];
    for (slot, (_, rel, size)) in out.iter_mut().zip(found) {
        let centre = (to_render * rel / radius).as_vec3();
        *slot = centre.extend((size / radius) as f32);
    }
    out
}
