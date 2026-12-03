//! The trail of something flying, drawn as a ribbon of quads through its past places that faces the
//! eye, tapers from its head to nothing and fades to nothing at both ends: glossy as a wet thing is,
//! or, for the wake of something hot, glowing and cooling from its head to its tail along [`ramp`].

use bevy::prelude::*;

use super::heat::ramp;
use super::quad::{Corner, Quad, View, least};
use super::tune::HOT;
use crate::render::smoothstep;

/// Returns the opacity along a trail at `t`, 0 at its head and 1 at its tail: none at either end, the
/// most a quarter of the way back, so the trail starts just behind what flies.
fn along(t: f32) -> f32 {
    smoothstep(0.0, 0.25, t) * (1.0 - t)
}

/// How a ribbon looks: its width in metres at its head, its linear RGB colour and the fade code of its
/// corners, minus its wetness or, at [`HOT`], glowing.
pub type Band = (f32, [f32; 3], f32);

/// Returns edge `k` of the ribbon through `points`, of `last` segments, of the width and colour of
/// `band` at its head, seen from `view`: its middle, half its span across, its normal and its colour
/// with opacity, cooled along its length when it glows.
fn edge(points: &[Vec3], k: usize, last: f32, (width, colour, code): Band, view: &View) -> Edge {
    let at = points[k];
    let next = points[(k + 1).min(points.len() - 1)];
    let prev = points[k.saturating_sub(1)];
    let side = (prev - next).cross(view.eye - at).normalize_or_zero();
    let least = least(view.eye.distance(at)) * 2.0 / 3.0;
    let wide = width.max(least) * (1.0 - k as f32 / (last + 1.0));
    let normal = (view.eye - at).normalize_or(view.up);
    let t = k as f32 / last;
    let hue = if code <= HOT { ramp(colour, t) } else { colour };
    let tone = Vec3::from_array(hue).extend(along(t)).to_array();
    (at, side * 0.5 * wide, normal, tone)
}

/// One edge across a ribbon: its middle, half its span, its normal and its colour with opacity.
type Edge = (Vec3, Vec3, Vec3, [f32; 4]);

/// Returns the corner of a ribbon at `at`, lit by `normal`, of `colour`, at `x` across it, with the
/// fade `code` of its band.
fn rim(at: Vec3, normal: Vec3, colour: [f32; 4], x: f32, code: f32) -> Corner {
    Corner {
        at,
        normal,
        colour,
        uv: [x, 0.0],
        fade: [0.0, code],
    }
}

/// Writes the ribbon through `points`, newest first, as wide as `look` at its head and tapering to
/// nothing, facing the eye of `view`, into `out`. Returns the quads written.
pub fn ribbon(points: &[Vec3], look: Band, view: &View, out: &mut [Quad]) -> usize {
    let n = points.len().saturating_sub(1).min(out.len());
    let last = n.max(1) as f32;
    for (k, quad) in out.iter_mut().take(n).enumerate() {
        let (a, sa, na, ca) = edge(points, k, last, look, view);
        let (b, sb, nb, cb) = edge(points, k + 1, last, look, view);
        let code = look.2;
        *quad = [
            rim(a - sa, na, ca, -1.0, code),
            rim(a + sa, na, ca, 1.0, code),
            rim(b + sb, nb, cb, 1.0, code),
            rim(b - sb, nb, cb, -1.0, code),
        ];
    }
    n
}
