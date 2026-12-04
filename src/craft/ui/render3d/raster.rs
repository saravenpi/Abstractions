//! The software rasterizer of the thumbnails: an orthographic three-quarter view of the triangles
//! of a model, lit at each sample with its own normal, several samples to a pixel.

use bevy::prelude::*;

use super::shade::lit;
use crate::craft::model::Tri;

/// Samples along each side of a pixel.
pub(super) const FINE: usize = 3;

/// The samples of a picture: the linear colour and the depth of the nearest surface at each.
pub(super) struct Samples {
    /// Samples along one side.
    pub side: usize,
    /// The linear colour at each sample.
    pub color: Vec<Vec3>,
    /// The depth at each sample, or negative infinity where nothing is drawn.
    pub depth: Vec<f32>,
}

/// Returns the middle and the larger side of the box that holds `tris` turned by `rot`.
fn frame(tris: &[Tri], rot: Quat) -> (Vec3, f32) {
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for tri in tris {
        for v in tri.v {
            let p = rot * v;
            lo = lo.min(p);
            hi = hi.max(p);
        }
    }
    ((lo + hi) * 0.5, (hi.x - lo.x).max(hi.y - lo.y).max(0.01))
}

/// Returns the first and the last sample that the coordinates `c` of a triangle cover along one
/// axis of a picture `w` samples wide.
fn span(c: [f32; 3], w: usize) -> (usize, usize) {
    let lo = c.iter().copied().fold(f32::MAX, f32::min).floor().max(0.0) as usize;
    let hi = (c.iter().copied().fold(f32::MIN, f32::max).ceil().max(0.0) as usize).min(w - 1);
    (lo, hi)
}

/// Returns the weights of the corners of the triangle `s`, whose barycentric denominator is
/// `denom`, at the middle of the sample `(x, y)`, when it covers it.
fn weights(s: [Vec3; 3], denom: f32, (x, y): (usize, usize)) -> Option<[f32; 3]> {
    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
    let w0 = ((s[1].y - s[2].y) * (px - s[2].x) + (s[2].x - s[1].x) * (py - s[2].y)) / denom;
    let w1 = ((s[2].y - s[0].y) * (px - s[2].x) + (s[0].x - s[2].x) * (py - s[2].y)) / denom;
    let w2 = 1.0 - w0 - w1;
    (w0 >= -0.001 && w1 >= -0.001 && w2 >= -0.001).then_some([w0, w1, w2])
}

/// Draws the triangle `tri`, whose corners on the picture are `s` and whose turned normals are
/// `n`, into `to` wherever it is nearer than what is there. A triangle seen edge on draws nothing.
fn fill(to: &mut Samples, tri: &Tri, s: [Vec3; 3], n: [Vec3; 3]) {
    let denom = (s[1].y - s[2].y) * (s[0].x - s[2].x) + (s[2].x - s[1].x) * (s[0].y - s[2].y);
    if denom.abs() < 1e-5 {
        return;
    }
    let (x0, x1) = span(s.map(|q| q.x), to.side);
    let (y0, y1) = span(s.map(|q| q.y), to.side);
    let spots = (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| (x, y)));
    for (x, y) in spots {
        let at = y * to.side + x;
        let near = weights(s, denom, (x, y))
            .map(|w| (w, w[0] * s[0].z + w[1] * s[1].z + w[2] * s[2].z))
            .filter(|(_, z)| *z > to.depth[at]);
        if let Some((w, z)) = near {
            let normal = (n[0] * w[0] + n[1] * w[1] + n[2] * w[2]).normalize_or(Vec3::Z);
            let facing = normal * normal.z.signum();
            (to.depth[at], to.color[at]) = (z, lit(tri.color, tri.finish, facing));
        }
    }
}

/// Returns the samples of `tris` seen from the three-quarter view, the model turned `yaw` radians
/// about the upright first, in a picture `pixels` wide.
pub(super) fn raster_tris(tris: &[Tri], pixels: usize, yaw: f32) -> Samples {
    let side = pixels * FINE;
    let mut to = Samples {
        side,
        color: vec![Vec3::ZERO; side * side],
        depth: vec![f32::NEG_INFINITY; side * side],
    };
    if tris.is_empty() {
        return to;
    }
    let rot = Quat::from_euler(EulerRot::YXZ, -0.68, 0.42, 0.0) * Quat::from_rotation_y(yaw);
    let (mid, span) = frame(tris, rot);
    let scale = (side as f32 * 0.8) / span;
    let half = side as f32 * 0.5;
    for tri in tris {
        let place = |v: Vec3| {
            let q = rot * v;
            Vec3::new(
                (q.x - mid.x) * scale + half,
                half - (q.y - mid.y) * scale,
                q.z,
            )
        };
        fill(&mut to, tri, tri.v.map(place), tri.n.map(|n| rot * n));
    }
    to
}
