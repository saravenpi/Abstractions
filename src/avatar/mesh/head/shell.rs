//! The contoured asymmetric cranial shell of the helmet: temple taper, occipital sweep, crown
//! at `y = 0.350` m and a recessed dark eye cavity behind the visor.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::avatar::tune::{DARK, SHADE, SHELL};
use crate::skin::{Detail, Rgb, Soup};

/// Superellipse exponent of the cranial cross-sections.
const ROUND: f32 = 2.5;

/// Stations from the neck collar up to the crown: height, half width, front Z, rear Z and temple
/// taper share.
const SECTIONS: [[f32; 5]; 8] = [
    [0.028, 0.114, -0.106, 0.106, 0.00],
    [0.078, 0.148, -0.142, 0.124, 0.04],
    [0.135, 0.166, -0.148, 0.148, 0.06],
    [0.180, 0.172, -0.146, 0.160, 0.08],
    [0.220, 0.173, -0.146, 0.165, 0.09],
    [0.268, 0.166, -0.154, 0.158, 0.10],
    [0.316, 0.134, -0.126, 0.132, 0.08],
    [0.350, 0.068, -0.068, 0.076, 0.04],
];

/// Section indices kept at the far detail level.
const FAR: [usize; 6] = [0, 1, 2, 4, 6, 7];

/// Shapes a signed unit coordinate onto the superellipse curve.
fn curve(t: f32) -> f32 {
    t.signum() * t.abs().powf(2.0 / ROUND)
}

/// Evaluates a point on section `sec` at azimuth `angle` and radial `offset` in meters.
fn at([y, hx, zf, zb, taper]: [f32; 5], angle: f32, offset: f32) -> Vec3 {
    let (cx, sz) = (curve(angle.cos()), curve(angle.sin()));
    let (z_mid, hz) = (0.5 * (zf + zb), 0.5 * (zb - zf));
    let front = (-sz - 0.15).max(0.0) / 0.85;
    let rx = hx * (1.0 - taper * front) + offset;
    Vec3::new(cx * rx, y, z_mid + sz * (hz + offset))
}

/// Returns the point on the cranial shell surface at height `y`, azimuth `angle` and radial
/// `offset` in meters.
pub(in crate::avatar::mesh) fn surface(y: f32, angle: f32, offset: f32) -> Vec3 {
    let pair = SECTIONS
        .windows(2)
        .find(|p| y <= p[1][0])
        .unwrap_or(&SECTIONS[6..]);
    let t = ((y - pair[0][0]) / (pair[1][0] - pair[0][0])).clamp(0.0, 1.0);
    let sec = std::array::from_fn(|k| pair[0][k] + (pair[1][k] - pair[0][k]) * t);
    at(sec, angle, offset)
}

/// Builds the vertex ring of section `sec` with `sides` corners.
fn ring(sec: [f32; 5], sides: u32) -> Vec<Vec3> {
    (0..sides)
        .map(|i| at(sec, i as f32 / sides as f32 * TAU, 0.0))
        .collect()
}

/// Closes one end of the shell with a triangle fan facing `out`.
fn lid(soup: &mut Soup, ring: &[Vec3], out: Vec3, rgb: Rgb) {
    let heart = ring.iter().sum::<Vec3>() / ring.len() as f32;
    for (i, &corner) in ring.iter().enumerate() {
        soup.tri([heart, corner, ring[(i + 1) % ring.len()]], out, rgb);
    }
}

/// Chooses the plate colour from face height and outward normal: dark cavity behind the visor,
/// slate neck skirt, bone dome elsewhere.
fn tone(mid_y: f32, out: Vec3) -> Rgb {
    if mid_y < 0.07 {
        SHADE
    } else if mid_y > 0.13 && mid_y < 0.27 && out.z < -0.45 {
        DARK
    } else {
        SHELL
    }
}

/// Builds the cranial shell at `detail` into `soup`.
pub(super) fn shell(soup: &mut Soup, detail: Detail) {
    let sides = if detail.near() { 20 } else { 10 };
    let rings: Vec<Vec<Vec3>> = match detail {
        Detail::Near => SECTIONS.iter().map(|&s| ring(s, sides)).collect(),
        Detail::Far => FAR.iter().map(|&i| ring(SECTIONS[i], sides)).collect(),
    };
    let heart = |r: &[Vec3]| r.iter().sum::<Vec3>() / r.len() as f32;
    for pair in rings.windows(2) {
        let middle = (heart(&pair[0]) + heart(&pair[1])) * 0.5;
        for i in 0..pair[0].len() {
            let j = (i + 1) % pair[0].len();
            let quad = [pair[0][i], pair[0][j], pair[1][j], pair[1][i]];
            let mid = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25;
            let out = mid - middle;
            soup.quad(quad, out, tone(mid.y, out.normalize_or_zero()));
        }
    }
    lid(soup, &rings[0], Vec3::NEG_Y, SHADE);
    lid(soup, &rings[rings.len() - 1], Vec3::Y, SHELL);
}
