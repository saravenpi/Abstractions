//! The solid ground as the camera sees it: where no collider is loaded yet, the camera still
//! stops on the ground the terrain mesh draws, dug where it was dug, so it never looks from under
//! the planet nor from under the floor of a hole.

use bevy::prelude::*;

use crate::space::Anchor;
use crate::world::Solid;

/// Samples along a cast tested against the solid ground.
const STEPS: usize = 12;

/// Returns how far a sphere of `radius` travels from `origin` along the unit `direction` before
/// it reaches the solid ground `solid`, within `max` metres, or `None` when it stays above it.
pub fn drawn(
    (solid, anchor): (&Solid, &Anchor),
    (origin, direction): (Vec3, Vec3),
    max: f32,
    radius: f32,
) -> Option<f32> {
    let terrain = solid.terrain();
    if !terrain.globe().has_ground() {
        return None;
    }
    let under = |distance: f32| {
        let chart = terrain.locate(anchor.to_frame(origin + direction * distance));
        chart.y - radius < solid.floor(chart)
    };
    if under(0.0) {
        return None;
    }
    (1..=STEPS)
        .map(|step| max * step as f32 / STEPS as f32)
        .find(|distance| under(*distance))
        .map(|distance| (distance - max / STEPS as f32).max(0.0))
}

#[cfg(test)]
#[path = "ground_tests.rs"]
mod tests;
