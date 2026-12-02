//! Baking the plant atlas into the three maps a material reads: a tint that darkens the hollows and is clear
//! off the leaves, a normal map of the relief and a roughness map, each with its smaller levels so the detail
//! does not shimmer from a distance, the leaves of the tint as full in each as in the finest. The maps are
//! baked once, by the first thread that asks.

use std::sync::OnceLock;

use bevy::math::Vec3;

use super::atlas::{SIDE, Spot, spot};
use super::coverage::{goals, keep};
use super::leafage::leaf;
use super::relief::bark;

/// Levels of every map, each half as wide as the one before.
pub const LEVELS: u32 = 5;

/// Share of its colour a surface loses in the deepest hollows.
pub const SHADE: f32 = 0.35;

/// Slope of the surface for a height step of 1 between the texels on both sides of one, for bark and for leaf.
const DEPTH: [f32; 2] = [3.0, 1.2];

/// Roughness in the hollows and on the crests, for bark and for leaf.
const ROUGH: [[f32; 2]; 2] = [[0.95, 0.8], [0.62, 0.45]];

/// The maps of the atlas, four bytes per texel, row by row, every level after the one before.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maps {
    /// Grey tint in sRGB, clear where a leaf tile shows nothing.
    pub tint: Vec<u8>,
    /// Tangent space normals.
    pub normal: Vec<u8>,
    /// Roughness in green, no metal in blue.
    pub rough: Vec<u8>,
}

/// One texel of the atlas before it is written.
#[derive(Debug, Clone, Copy)]
struct Sample {
    /// Height of the relief, from 0 to 1.
    height: f32,
    /// False where a leaf tile shows nothing.
    solid: bool,
    /// True in the leaf half of the atlas.
    leafy: bool,
}

/// Returns `v` from 0 to 1 as a byte.
fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Returns what the atlas holds at the texel `x`, `y` of its finest level.
fn sample(x: usize, y: usize) -> Sample {
    let share = |i: usize| (i as f32 + 0.5) / SIDE as f32;
    match spot(share(x), share(y)) {
        Spot::Bark(kind, u, round) => Sample {
            height: bark(kind, u, round),
            solid: true,
            leafy: false,
        },
        Spot::Leaf(kind, along, across) => {
            let height = leaf(kind, along, across);
            Sample {
                height: height.unwrap_or(0.5),
                solid: height.is_some(),
                leafy: true,
            }
        }
    }
}

/// Returns the row after row `y`, or the one before it: within a band of bark the rows wrap, since the band
/// goes once round the trunk, and in the leaf half they stop at its edges.
fn beside(y: usize, after: bool) -> usize {
    let band = SIDE / 8;
    if y >= SIDE / 2 {
        return if after {
            (y + 1).min(SIDE - 1)
        } else {
            (y - 1).max(SIDE / 2)
        };
    }
    let (base, row) = (y / band * band, y % band);
    base + if after {
        (row + 1) % band
    } else {
        (row + band - 1) % band
    }
}

/// Returns the tint, the normal and the roughness of texel `x`, `y` of `field`, the samples of the finest
/// level row by row.
fn texel(field: &[Sample], x: usize, y: usize) -> [[u8; 4]; 3] {
    let at = |x: usize, y: usize| field[y * SIDE + x % SIDE];
    let here = at(x, y);
    let kind = usize::from(here.leafy);
    let across = at(x + 1, y).height - at(x + SIDE - 1, y).height;
    let down = at(x, beside(y, true)).height - at(x, beside(y, false)).height;
    let n = Vec3::new(-across * DEPTH[kind], -down * DEPTH[kind], 1.0).normalize();
    let tint = byte((1.0 - SHADE * (1.0 - here.height)).powf(1.0 / 2.2));
    let rough = byte(ROUGH[kind][0] + (ROUGH[kind][1] - ROUGH[kind][0]) * here.height);
    let alpha = if here.solid { 255 } else { 0 };
    [
        [tint, tint, tint, alpha],
        [0.5 + 0.5 * n.x, 0.5 + 0.5 * n.y, 0.5 + 0.5 * n.z, 1.0].map(byte),
        [255, rough, 0, 255],
    ]
}

/// Returns the level half as wide as `texels`, a square level `side` texels wide: each texel the mean of four.
fn halve(texels: &[u8], side: usize) -> Vec<u8> {
    let half = side / 2;
    let mean = |x: usize, y: usize, channel: usize| {
        let at = |dx: usize, dy: usize| {
            u32::from(texels[4 * ((2 * y + dy) * side + 2 * x + dx) + channel])
        };
        ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8
    };
    (0..4 * half * half)
        .map(|i| mean((i / 4) % half, (i / 4) / half, i % 4))
        .collect()
}

/// Returns `texels`, a level [`SIDE`] wide, followed by its smaller levels, [`LEVELS`] in all. Each level is
/// the mean of the one before; with `cut`, the leaf tiles of each smaller level keep the share of texels
/// drawn of the finest, see [`keep`].
fn chain(texels: Vec<u8>, cut: bool) -> Vec<u8> {
    let shares = cut.then(|| goals(&texels, SIDE));
    let mut all = texels.clone();
    let (mut level, mut side) = (texels, SIDE);
    for _ in 1..LEVELS {
        level = halve(&level, side);
        side /= 2;
        match &shares {
            Some(shares) => all.extend(keep(&level, side, shares)),
            None => all.extend(&level),
        }
    }
    all
}

/// Returns the maps of the atlas, baked the first time.
pub fn maps() -> &'static Maps {
    static MAPS: OnceLock<Maps> = OnceLock::new();
    MAPS.get_or_init(|| {
        let field: Vec<Sample> = (0..SIDE * SIDE)
            .map(|i| sample(i % SIDE, i / SIDE))
            .collect();
        let mut levels: [Vec<u8>; 3] = Default::default();
        for i in 0..SIDE * SIDE {
            let texels = texel(&field, i % SIDE, i / SIDE);
            for (level, bytes) in levels.iter_mut().zip(texels) {
                level.extend(bytes);
            }
        }
        let [tint, normal, rough] = levels;
        Maps {
            tint: chain(tint, true),
            normal: chain(normal, false),
            rough: chain(rough, false),
        }
    })
}
