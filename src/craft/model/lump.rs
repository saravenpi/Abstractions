//! The lump: a ball of facets pushed in and out. Rocks, nuggets, knobs, glands.

use bevy::prelude::*;

use super::emit::face;
use super::{Skin, Tri};

/// How a lump is roughened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rough {
    /// The seed of its bumps.
    pub seed: u32,
    /// How finely it is cut: 0 for 20 facets, 1 for 80, 2 for 320.
    pub level: u8,
    /// How far its bumps push, as a share of its radius.
    pub rough: f32,
    /// True for a round surface, false for flat facets.
    pub smooth: bool,
}

impl Rough {
    /// Returns a lump of `seed` cut `level` times, `rough` uneven, round when `smooth`.
    pub const fn cut(seed: u32, level: u8, rough: f32, smooth: bool) -> Self {
        Self {
            seed,
            level,
            rough,
            smooth,
        }
    }

    /// Returns a faceted rock of `seed`.
    pub const fn rock(seed: u32) -> Self {
        Self {
            seed,
            level: 1,
            rough: 0.22,
            smooth: false,
        }
    }

    /// Returns a smooth pebble of `seed`.
    pub const fn pebble(seed: u32) -> Self {
        Self {
            seed,
            level: 2,
            rough: 0.08,
            smooth: true,
        }
    }
}

/// Returns a number from 0 to 1 that `n` gives, the same each time.
pub fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// The golden ratio, which places the corners of a ball of 20 facets.
const T: f32 = std::f32::consts::GOLDEN_RATIO;

/// The twelve corners of a ball of 20 facets, before they are brought to its surface.
#[rustfmt::skip]
const CORNERS: [[f32; 3]; 12] = [
    [-1.0, T, 0.0], [1.0, T, 0.0], [-1.0, -T, 0.0], [1.0, -T, 0.0],
    [0.0, -1.0, T], [0.0, 1.0, T], [0.0, -1.0, -T], [0.0, 1.0, -T],
    [T, 0.0, -1.0], [T, 0.0, 1.0], [-T, 0.0, -1.0], [-T, 0.0, 1.0],
];

/// The 20 facets of the ball, by its corners.
#[rustfmt::skip]
const FACES: [[usize; 3]; 20] = [
    [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11],
    [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
    [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9],
    [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
];

/// Returns the corners and the faces of a ball of 20 facets, each cut in four `level` times.
fn ball(level: u8) -> (Vec<Vec3>, Vec<[usize; 3]>) {
    let mut corners: Vec<Vec3> = CORNERS.map(|p| Vec3::from_array(p).normalize()).to_vec();
    let mut faces = FACES.to_vec();
    for _ in 0..level {
        faces = split(&mut corners, &faces);
    }
    (corners, faces)
}

/// Returns `faces` each cut in four, the new corners added to `corners` once each.
fn split(corners: &mut Vec<Vec3>, faces: &[[usize; 3]]) -> Vec<[usize; 3]> {
    let middle = |a: usize, b: usize, corners: &mut Vec<Vec3>| {
        let at = ((corners[a] + corners[b]) * 0.5).normalize();
        match corners.iter().position(|c| c.distance_squared(at) < 1e-10) {
            Some(found) => found,
            None => {
                corners.push(at);
                corners.len() - 1
            }
        }
    };
    let mut cut = Vec::with_capacity(faces.len() * 4);
    for &[a, b, c] in faces {
        let (ab, bc, ca) = (
            middle(a, b, corners),
            middle(b, c, corners),
            middle(c, a, corners),
        );
        cut.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
    }
    cut
}

/// Returns how far the bumps of `rough` push the point of the ball along `dir`, about 1.
fn swell(dir: Vec3, rough: Rough) -> f32 {
    let wave = |k: u32| {
        let seed = rough.seed.wrapping_mul(31).wrapping_add(k * 7);
        let way = Vec3::new(hash(seed), hash(seed + 1), hash(seed + 2)) * 2.0 - 1.0;
        let pace = 1.6 + 2.6 * hash(seed + 3);
        (way.normalize_or(Vec3::X).dot(dir) * pace + hash(seed + 4) * std::f32::consts::TAU).sin()
    };
    1.0 + rough.rough * (wave(0) + wave(1) * 0.7 + wave(2) * 0.5) / 2.2
}

/// Appends a lump about `at`, `radii` along each axis, roughened as `rough` says.
pub fn lump(out: &mut Vec<Tri>, [at, radii]: [Vec3; 2], rough: Rough, skin: Skin) {
    let (corners, faces) = ball(rough.level);
    let placed: Vec<Vec3> = corners
        .iter()
        .map(|&dir| at + dir * swell(dir, rough) * radii)
        .collect();
    let mut normals = vec![Vec3::ZERO; corners.len()];
    for &[a, b, c] in &faces {
        let n = (placed[b] - placed[a]).cross(placed[c] - placed[a]);
        for i in [a, b, c] {
            normals[i] += n;
        }
    }
    for [a, b, c] in faces {
        let v = [placed[a], placed[b], placed[c]];
        let flat = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or(Vec3::Y);
        let n = match rough.smooth {
            true => [a, b, c].map(|i| normals[i].normalize_or(flat)),
            false => [flat; 3],
        };
        face(out, v, n, skin);
    }
}
