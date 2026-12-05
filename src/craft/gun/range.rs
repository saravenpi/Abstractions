//! The range of a round: full damage up to the range of its gun, then a smooth fall to a floor
//! share at [`FALLOFF_FAR`] times the range.

use bevy::prelude::*;

use super::BulletTracer;
use super::tune::{FALLOFF_FAR, FALLOFF_FLOOR};

/// Returns the share of its damage a round keeps after `flown` metres from a gun of `range`
/// metres: 1 up to the range, then a smoothstep down to [`FALLOFF_FLOOR`] at [`FALLOFF_FAR`] times
/// the range, and the floor past it.
pub fn falloff(flown: f32, range: f32) -> f32 {
    let span = (range * (FALLOFF_FAR - 1.0)).max(f32::EPSILON);
    let t = ((flown - range) / span).clamp(0.0, 1.0);
    1.0 - (1.0 - FALLOFF_FLOOR) * t * t * (3.0 - 2.0 * t)
}

/// Returns the share of its damage `tracer` carries to `at`, a point on the segment it swept this
/// step: the distance flown is cut back from the end of the step to that point.
pub fn carried(tracer: &BulletTracer, at: Vec3) -> f32 {
    let flown = (tracer.flown - at.distance(tracer.pos)).max(0.0);
    falloff(flown, tracer.range)
}
