//! The trail of something flying, drawn as a ribbon of quads through its past places that faces the
//! eye, tapers from its head to nothing and fades to nothing at both ends, glossy as a wet thing is.

use bevy::prelude::*;

use super::quad::{Corner, Quad, View, least};
use super::tune::TRAIL_WET;
use crate::render::smoothstep;

/// Returns the opacity along a trail at `t`, 0 at its head and 1 at its tail: none at either end, the
/// most a quarter of the way back, so the trail starts just behind what flies.
fn along(t: f32) -> f32 {
    smoothstep(0.0, 0.25, t) * (1.0 - t)
}

/// Returns edge `k` of the ribbon through `points`, of `last` segments, `width` metres wide at its
/// head, of linear `colour`, seen from `view`: its middle, half its span across, its normal and its
/// colour with opacity.
fn edge(
    points: &[Vec3],
    k: usize,
    last: f32,
    (width, colour): (f32, [f32; 3]),
    view: &View,
) -> Edge {
    let at = points[k];
    let next = points[(k + 1).min(points.len() - 1)];
    let prev = points[k.saturating_sub(1)];
    let side = (prev - next).cross(view.eye - at).normalize_or_zero();
    let least = least(view.eye.distance(at)) * 2.0 / 3.0;
    let wide = width.max(least) * (1.0 - k as f32 / (last + 1.0));
    let normal = (view.eye - at).normalize_or(view.up);
    let tone = Vec3::from_array(colour)
        .extend(along(k as f32 / last))
        .to_array();
    (at, side * 0.5 * wide, normal, tone)
}

/// One edge across a ribbon: its middle, half its span, its normal and its colour with opacity.
type Edge = (Vec3, Vec3, Vec3, [f32; 4]);

/// Returns the corner of a ribbon at `at`, lit by `normal`, of `colour`, at `x` across it.
fn rim(at: Vec3, normal: Vec3, colour: [f32; 4], x: f32) -> Corner {
    Corner {
        at,
        normal,
        colour,
        uv: [x, 0.0],
        fade: [0.0, -TRAIL_WET],
    }
}

/// Writes the ribbon through `points`, newest first, `width` metres wide at its head and tapering to
/// nothing, of linear `colour`, facing the eye of `view`, into `out`. Returns the quads written.
pub fn ribbon(points: &[Vec3], look: (f32, [f32; 3]), view: &View, out: &mut [Quad]) -> usize {
    let n = points.len().saturating_sub(1).min(out.len());
    let last = n.max(1) as f32;
    for (k, quad) in out.iter_mut().take(n).enumerate() {
        let (a, sa, na, ca) = edge(points, k, last, look, view);
        let (b, sb, nb, cb) = edge(points, k + 1, last, look, view);
        *quad = [
            rim(a - sa, na, ca, -1.0),
            rim(a + sa, na, ca, 1.0),
            rim(b + sb, nb, cb, 1.0),
            rim(b - sb, nb, cb, -1.0),
        ];
    }
    n
}
