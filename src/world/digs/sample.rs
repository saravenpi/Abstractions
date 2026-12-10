//! Crater depth at a point of a planet, and the test of which stamps reach a chunk.

use bevy::math::DVec3;

use super::DigStamp;
use super::map::{CHUNK_CULL_MARGIN, MAX_DIG_DEPTH};

/// Evaluates cumulative crater depression in metres at unit direction `dir` across `stamps`.
pub(super) fn sample_stamps<'a>(
    stamps: impl IntoIterator<Item = &'a DigStamp>,
    dir: DVec3,
    globe_radius: f64,
) -> f32 {
    let mut total = 0.0_f32;
    for stamp in stamps {
        let sd = DVec3::from_array(stamp.dir).normalize_or(DVec3::Y);
        let dist = dir.distance(sd) * globe_radius;
        if dist < f64::from(stamp.radius) && stamp.radius > 0.01 {
            let t = (dist / f64::from(stamp.radius)) as f32;
            let w = 0.5 * (1.0 + (std::f32::consts::PI * t).cos());
            total += w * stamp.depth.max(0.0);
        }
    }
    total.min(MAX_DIG_DEPTH)
}

/// Returns whether a dig stamp is near enough to touch a chunk centred at `center`.
pub(super) fn stamp_near_chunk(center: DVec3, stamp: &DigStamp, globe_radius: f64) -> bool {
    let sd = DVec3::from_array(stamp.dir).normalize_or(DVec3::Y);
    center.distance(sd) * globe_radius <= CHUNK_CULL_MARGIN + f64::from(stamp.radius.max(0.0))
}
