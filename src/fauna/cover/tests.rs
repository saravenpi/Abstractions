//! Tests of the coverings: every relief stays in range and tiles, the maps have the size of their
//! texture with all its levels, and scales stand higher than the folds between them.

use super::bake::{SIDE, chain, maps};
use super::finish;
use super::relief::height;
use crate::life::body::fine::Cover;

#[test]
fn every_relief_stays_in_range_and_tiles() {
    for cover in Cover::ALL {
        for i in 0..400 {
            let (u, v) = (0.618 * i as f32 % 1.0, 0.377 * i as f32 % 1.0);
            let h = height(cover, u, v);
            assert!((0.0..=1.0).contains(&h), "{cover:?} at {u} {v} is {h}");
            let across = height(cover, u + 1.0, v);
            let down = height(cover, u, v + 1.0);
            assert!((h - across).abs() < 0.05, "{cover:?} does not tile across");
            assert!((h - down).abs() < 0.05, "{cover:?} does not tile down");
        }
    }
}

#[test]
fn the_maps_fill_their_texture_and_all_its_levels() {
    let texels = 4 * SIDE * SIDE;
    let made = maps(Cover::Scales, &finish(Cover::Scales));
    assert_eq!(
        [made.tint.len(), made.normal.len(), made.rough.len()],
        [texels; 3]
    );
    assert!(made.normal.chunks_exact(4).all(|n| n[2] > 127));
    assert!(made.rough.chunks_exact(4).all(|r| r[2] == 0));
    let (all, levels) = chain(made.tint);
    assert_eq!(levels, SIDE.ilog2() + 1);
    let whole: usize = (0..levels).map(|level| 4 * (SIDE >> level).pow(2)).sum();
    assert_eq!(all.len(), whole);
}

#[test]
fn scales_have_relief() {
    let share = |i: usize| (i as f32 + 0.5) / SIDE as f32;
    let heights: Vec<f32> = (0..SIDE * SIDE)
        .map(|i| height(Cover::Scales, share(i % SIDE), share(i / SIDE)))
        .collect();
    let low = heights.iter().copied().fold(f32::MAX, f32::min);
    let high = heights.iter().copied().fold(f32::MIN, f32::max);
    assert!(high - low > 0.3, "scales are flat: {low} to {high}");
}
