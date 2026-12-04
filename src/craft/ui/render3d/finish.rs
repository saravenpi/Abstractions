//! The last step of a thumbnail: its samples gathered into pixels with soft edges, over the dark
//! outline that keeps it readable on any ground.

use bevy::prelude::*;

use super::raster::{FINE, Samples};
use super::shade::byte;

/// The linear colour of the outline.
const INK: Vec3 = Vec3::new(0.003, 0.004, 0.005);

/// The share of a pixel a model must cover to count as part of its silhouette.
const SOLID: f32 = 0.3;

/// Returns the mean linear colour of the covered samples of the pixel `(x, y)` of `from`, and the
/// share of the pixel they cover.
fn mean(from: &Samples, (x, y): (usize, usize)) -> (Vec3, f32) {
    let sample = |i: usize| (y * FINE + i / FINE) * from.side + x * FINE + i % FINE;
    let covered = (0..FINE * FINE)
        .map(sample)
        .filter(|at| from.depth[*at] > f32::NEG_INFINITY);
    let (sum, hit) = covered.fold((Vec3::ZERO, 0.0), |(sum, hit), at| {
        (sum + from.color[at], hit + 1.0)
    });
    (sum / f32::max(hit, 1.0), hit / (FINE * FINE) as f32)
}

/// Returns, for each pixel of a picture `size` wide, the mean linear colour of its covered
/// samples and the share of it they cover.
fn gather(from: &Samples, size: usize) -> Vec<(Vec3, f32)> {
    (0..size * size)
        .map(|i| mean(from, (i % size, i / size)))
        .collect()
}

/// Returns the strength of the outline at the pixel `(ix, iy)` of `cover`, `size` pixels wide:
/// strong beside the silhouette, softer where its shadow falls `reach_px` down and right, or none.
fn edge(cover: &[(Vec3, f32)], size: usize, (ix, iy): (isize, isize), reach_px: usize) -> f32 {
    let solid = |x: isize, y: isize| -> bool {
        let inside = x >= 0 && y >= 0 && x < size as isize && y < size as isize;
        inside && cover[y as usize * size + x as usize].1 >= SOLID
    };
    let near = solid(ix - 1, iy) || solid(ix + 1, iy) || solid(ix, iy - 1) || solid(ix, iy + 1);
    let drop = reach_px > 0 && solid(ix - reach_px as isize, iy - reach_px as isize);
    match (near, drop) {
        (true, _) => 0.7,
        (false, true) => 0.5,
        (false, false) => 0.0,
    }
}

/// Returns the sRGB RGBA8 picture, `size` pixels wide, of the samples `from`: each pixel its model
/// colour over the outline, with the shadow `reach_px` away when it is not zero.
pub(super) fn picture(from: &Samples, size: usize, reach_px: usize) -> Vec<u8> {
    let cover = gather(from, size);
    let mut out = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let (color, share) = cover[y * size + x];
            let line = edge(&cover, size, (x as isize, y as isize), reach_px) * (1.0 - share);
            let alpha = share + line;
            if alpha <= 0.0 {
                continue;
            }
            let rgb = (color * share + INK * line) / alpha;
            let at = (y * size + x) * 4;
            let a = (alpha.min(1.0) * 255.0).round() as u8;
            out[at..at + 4].copy_from_slice(&[byte(rgb.x), byte(rgb.y), byte(rgb.z), a]);
        }
    }
    out
}
