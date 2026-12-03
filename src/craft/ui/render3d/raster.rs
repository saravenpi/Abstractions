//! The software rasterizer of the thumbnails: an orthographic isometric view of the triangles of a
//! model into a z-buffered RGBA8 picture, and the dark outline drawn round it.

use bevy::prelude::*;

use crate::craft::gun::mesh::Tri;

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

/// Returns the sRGB bytes of `color` lit by `light` across the normal `n`.
fn shade(color: [f32; 3], n: Vec3, light: Vec3) -> [u8; 3] {
    let diff = n.dot(light).abs();
    let gain = 0.34 + 0.66 * diff;
    color.map(|c| {
        let lit = (c * gain).clamp(0.0, 1.0).powf(1.0 / 2.2);
        (lit * 255.0).round() as u8
    })
}

/// Returns the first and the last pixel that the coordinates `c` of a triangle cover along one
/// axis of a picture `w` pixels wide.
fn span(c: [f32; 3], w: usize) -> (usize, usize) {
    let lo = c.iter().copied().fold(f32::MAX, f32::min).floor().max(0.0) as usize;
    let hi = (c.iter().copied().fold(f32::MIN, f32::max).ceil() as usize).min(w - 1);
    (lo, hi)
}

/// Returns the depth of the triangle `s`, whose barycentric denominator is `denom`, at the middle of
/// the pixel `(x, y)`, when it covers it.
fn depth(s: [Vec3; 3], denom: f32, (x, y): (usize, usize)) -> Option<f32> {
    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
    let w0 = ((s[1].y - s[2].y) * (px - s[2].x) + (s[2].x - s[1].x) * (py - s[2].y)) / denom;
    let w1 = ((s[2].y - s[0].y) * (px - s[2].x) + (s[0].x - s[2].x) * (py - s[2].y)) / denom;
    let w2 = 1.0 - w0 - w1;
    if w0 < -0.001 || w1 < -0.001 || w2 < -0.001 {
        return None;
    }
    Some(w0 * s[0].z + w1 * s[1].z + w2 * s[2].z)
}

/// Draws the triangle `s` in `rgb` into the picture `out`, `w` pixels wide, wherever it is nearer
/// than what `zbuf` holds. A triangle seen edge on draws nothing.
fn fill((out, zbuf): (&mut [u8], &mut [f32]), s: [Vec3; 3], rgb: [u8; 3], w: usize) {
    let denom = (s[1].y - s[2].y) * (s[0].x - s[2].x) + (s[2].x - s[1].x) * (s[0].y - s[2].y);
    if denom.abs() < 1e-4 {
        return;
    }
    let (x0, x1) = span(s.map(|q| q.x), w);
    let (y0, y1) = span(s.map(|q| q.y), w);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let Some(z) = depth(s, denom, (x, y)) else {
                continue;
            };
            let idx = y * w + x;
            if z > zbuf[idx] {
                zbuf[idx] = z;
                let off = idx * 4;
                out[off..off + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
        }
    }
}

/// Isometric view projection + z-buffer rasterization into RGBA8 bytes, the item turned `yaw`
/// radians about the upright first.
pub(super) fn raster_tris(tris: &[Tri], pixels: u32, yaw: f32) -> Vec<u8> {
    let w = pixels.max(8) as usize;
    let mut out = vec![0u8; w * w * 4];
    if tris.is_empty() {
        return out;
    }
    let rot = Quat::from_euler(EulerRot::YXZ, -0.68, 0.42, 0.0) * Quat::from_rotation_y(yaw);
    let light = Vec3::new(0.45, 0.72, 0.52).normalize();
    let (mid, span) = frame(tris, rot);
    let scale = (w as f32 * 0.78) / span;
    let half = w as f32 * 0.5;
    let mut zbuf = vec![f32::NEG_INFINITY; w * w];
    for tri in tris {
        let p: [Vec3; 3] = tri.v.map(|v| rot * v);
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Z);
        let s: [Vec3; 3] = p.map(|q| {
            Vec3::new(
                (q.x - mid.x) * scale + half,
                half - (q.y - mid.y) * scale,
                q.z,
            )
        });
        fill((&mut out, &mut zbuf), s, shade(tri.color, n, light), w);
    }
    out
}

/// Returns the alpha of the outline at the clear pixel `(ix, iy)` of the picture `orig`, `size`
/// pixels wide: strong beside an opaque pixel, softer where the shadow of one falls `reach_px`
/// down and right, or none.
fn edge(orig: &[u8], size: usize, (ix, iy): (isize, isize), reach_px: usize) -> Option<u8> {
    let opaque = |x: isize, y: isize| -> bool {
        if x < 0 || y < 0 || x >= size as isize || y >= size as isize {
            return false;
        }
        orig[(y as usize * size + x as usize) * 4 + 3] == 255
    };
    let near = opaque(ix - 1, iy) || opaque(ix + 1, iy) || opaque(ix, iy - 1) || opaque(ix, iy + 1);
    let drop = reach_px > 0 && opaque(ix - reach_px as isize, iy - reach_px as isize);
    match (near, drop) {
        (true, _) => Some(180),
        (false, true) => Some(128),
        (false, false) => None,
    }
}

/// Adds a dark crisp 1-px silhouette border + optional offset shadow onto transparent pixels.
pub(super) fn add_outline(buf: &mut [u8], size: usize, reach_px: usize) {
    let orig = buf.to_vec();
    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            if orig[idx + 3] != 0 {
                continue;
            }
            if let Some(alpha) = edge(&orig, size, (x as isize, y as isize), reach_px) {
                buf[idx..idx + 4].copy_from_slice(&[10, 12, 16, alpha]);
            }
        }
    }
}
