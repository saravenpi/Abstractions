//! Keeping the leaves as full from afar as near. Each smaller level of the atlas is the mean of the one before,
//! which blurs the cut-out edge of a leaf: a thin needle drops under the cutoff and vanishes, and the gaps
//! between needles fill. So the alpha of every leaf tile of a smaller level is stretched about the value that
//! keeps as many of its texels at or over the cutoff as at the finest level, after Ignacio Castaño, "Computing
//! Alpha Mipmaps".

use super::atlas::{ACROSS, Leaf};

/// Opacity of the tint under which a leaf is cut away.
pub const CUTOFF: f32 = 0.4;

/// Alpha in bytes a texel under its stretch point is held at or under, and one at or over it at or over: two
/// bytes either side of the cutoff, so filtering and rounding never move a texel across it.
const GAP: [f32; 2] = [CUTOFF * 255.0 - 2.0, CUTOFF * 255.0 + 2.0];

/// Returns true when a texel of alpha `alpha` in bytes is drawn, as the alpha mask of the material decides.
pub fn drawn(alpha: u8) -> bool {
    f32::from(alpha) / 255.0 >= CUTOFF
}

/// Returns the leaf tiles of a level `side` texels wide: the column and row of the first texel of each, and
/// its width in texels.
pub fn tiles(side: usize) -> impl Iterator<Item = [usize; 3]> {
    let width = side / ACROSS;
    (0..Leaf::ALL.len())
        .map(move |i| [(i % ACROSS) * width, side / 2 + (i / ACROSS) * width, width])
}

/// Returns where the alpha of each texel of `tile` sits in a level `side` texels wide, four bytes per texel.
fn alphas(side: usize, [x, y, width]: [usize; 3]) -> impl Iterator<Item = usize> {
    (0..width * width).map(move |i| 4 * ((y + i / width) * side + x + i % width) + 3)
}

/// Returns the share of the texels of `tile` in `texels`, a level `side` texels wide, that are drawn.
pub fn share(texels: &[u8], side: usize, tile: [usize; 3]) -> f32 {
    let kept = alphas(side, tile).filter(|&i| drawn(texels[i])).count();
    kept as f32 / (tile[2] * tile[2]) as f32
}

/// Returns the alpha in bytes from which the texels of `tile` in `texels`, a level `side` texels wide, should
/// be drawn so that the share drawn comes nearest `goal`: the highest such alpha when two come as near.
fn point(texels: &[u8], side: usize, tile: [usize; 3], goal: f32) -> u8 {
    let mut count = [0usize; 256];
    for i in alphas(side, tile) {
        count[usize::from(texels[i])] += 1;
    }
    let all = (tile[2] * tile[2]) as f32;
    let (mut best, mut miss, mut over) = (255u8, f32::MAX, 0usize);
    for alpha in (1..=255u8).rev() {
        over += count[usize::from(alpha)];
        let off = (over as f32 / all - goal).abs();
        if off < miss {
            (best, miss) = (alpha, off);
        }
    }
    best
}

/// Returns `alpha` in bytes stretched about `point`: from 0 to just under the cutoff below it, and from just
/// over the cutoff to 255 from it on.
fn stretch(alpha: u8, point: u8) -> u8 {
    let (a, p) = (f32::from(alpha), f32::from(point));
    let out = match alpha >= point {
        true => GAP[1] + (255.0 - GAP[1]) * (a - p + 1.0) / (256.0 - p),
        false => GAP[0] * a / (p - 1.0).max(1.0),
    };
    out.round().clamp(0.0, 255.0) as u8
}

/// Returns the share drawn of each leaf tile of `finest`, the finest level of the tint.
pub fn goals(finest: &[u8], side: usize) -> Vec<f32> {
    tiles(side).map(|tile| share(finest, side, tile)).collect()
}

/// Returns `level`, a smaller level of the tint `side` texels wide, with the alpha of each leaf tile stretched
/// so that as many of its texels are drawn as its share in `goals`.
pub fn keep(level: &[u8], side: usize, goals: &[f32]) -> Vec<u8> {
    let mut kept = level.to_vec();
    for (tile, &goal) in tiles(side).zip(goals) {
        let point = point(level, side, tile, goal);
        for i in alphas(side, tile) {
            kept[i] = stretch(level[i], point);
        }
    }
    kept
}
