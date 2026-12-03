//! Tests of the coverings: every relief stays in range and tiles, the maps have the size of their
//! texture with all its levels, scales stand higher than the folds between them, no baked tint is one
//! flat grey, and the fur texture thins out with height and matches the coordinates of the shells.

use super::bake::{SIDE, chain, maps};
use super::finish;
use super::fur::{ROWS, WIDE, texels};
use super::relief::height;
use crate::life::body::fine::{Cover, PLAIN, layer};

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
    assert!(made.normal.as_chunks::<4>().0.iter().all(|n| n[2] > 127));
    assert!(made.rough.as_chunks::<4>().0.iter().all(|r| r[2] == 0));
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

/// Returns the spread of the first channel of `texels`, four bytes each, in byte levels.
fn spread(texels: &[u8]) -> f32 {
    let tints: Vec<f32> = texels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|t| f32::from(t[0]))
        .collect();
    let mean = tints.iter().sum::<f32>() / tints.len() as f32;
    let square = |t: &f32| (t - mean) * (t - mean);
    (tints.iter().map(square).sum::<f32>() / tints.len() as f32).sqrt()
}

#[test]
fn no_baked_tint_is_one_flat_grey() {
    for cover in [Cover::Scales, Cover::Skin] {
        let spread = spread(&maps(cover, &finish(cover)).tint);
        assert!(spread > 6.0, "{cover:?} is flat: {spread} levels");
    }
    let fur = spread(&texels()[..4 * WIDE * (ROWS - 1)]);
    assert!(fur > 6.0, "fur is flat: {fur} levels");
}

#[test]
fn the_fur_texture_thins_out_with_height_and_fits_the_shells() {
    let fur = texels();
    assert_eq!(fur.len(), 4 * WIDE * ROWS);
    let whole = |row: usize| {
        let texels = fur[4 * WIDE * row..4 * WIDE * (row + 1)]
            .as_chunks::<4>()
            .0
            .iter();
        texels.filter(|t| t[3] == 255).count()
    };
    assert_eq!(whole(0), WIDE, "the skin under the coat is whole");
    assert_eq!(whole(ROWS - 1), WIDE, "what is not fur is whole");
    for row in 1..ROWS - 1 {
        assert!(whole(row) <= whole(row - 1), "row {row} is fuller");
    }
    assert!(
        whole(ROWS - 2) < WIDE / 4,
        "the tips are as full as the roots"
    );
    assert!(whole(ROWS / 2) > 0, "no strand reaches half the height");
    let middle = |row: usize| (row as f32 + 0.5) / ROWS as f32;
    assert!((layer(0.0) - middle(0)).abs() < 1e-6);
    assert!((layer(1.0) - middle(ROWS - 2)).abs() < 1e-6);
    assert!((PLAIN - middle(ROWS - 1)).abs() < 1e-6);
}
