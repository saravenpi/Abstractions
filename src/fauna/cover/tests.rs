//! Tests of the coverings: every material is made of numbers only, white so the mesh colours show,
//! each covering reads by its own gloss, and the fur texture thins out with height and matches the
//! coordinates of the shells.

use bevy::prelude::*;

use super::fur::{ROWS, WIDE, texels};
use super::{Covers, finish, material};
use crate::life::body::fine::{Cover, PLAIN, layer};

#[test]
fn every_material_is_numbers_only_and_white() {
    let mut images = Assets::<Image>::default();
    for cover in Cover::ALL {
        let made = material(cover, &mut images);
        assert!(
            made.normal_map_texture.is_none(),
            "{cover:?} has a relief map"
        );
        assert!(
            made.metallic_roughness_texture.is_none(),
            "{cover:?} has a gloss map"
        );
        assert_eq!(made.base_color_texture.is_some(), cover == Cover::Fur);
        let f = finish(cover);
        let shares = [f.rough, f.reflectance, f.coat.0, f.coat.1, f.through];
        assert!(shares.iter().all(|s| (0.0..=1.0).contains(s)), "{cover:?}");
    }
    assert_eq!(images.len(), 1, "only the fur texture is an image");
}

#[test]
fn each_covering_reads_by_its_gloss() {
    let [fur, scales, skin, shell] =
        [Cover::Fur, Cover::Scales, Cover::Skin, Cover::Shell].map(finish);
    assert!(fur.rough > skin.rough && skin.rough > scales.rough);
    assert_eq!(fur.coat.0, 0.0, "fur has no clear coat");
    assert!(scales.coat.0 > 0.0 && shell.coat.0 > scales.coat.0);
    assert!(
        shell.coat.1 < scales.coat.1,
        "a shell shines tighter than scales"
    );
    for cover in Cover::ALL {
        let through = finish(cover).through > 0.0;
        assert_eq!(through, cover == Cover::Membrane, "{cover:?}");
    }
}

#[test]
fn each_covering_is_made_once() {
    let (mut images, mut materials) = (
        Assets::<Image>::default(),
        Assets::<StandardMaterial>::default(),
    );
    let mut covers = Covers::default();
    let first = covers.paint(Cover::Scales, (&mut images, &mut materials));
    let again = covers.paint(Cover::Scales, (&mut images, &mut materials));
    let other = covers.paint(Cover::Shell, (&mut images, &mut materials));
    assert_eq!(first, again);
    assert_ne!(first, other);
    assert_eq!(materials.len(), 2);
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

#[test]
fn the_fur_texture_is_not_one_flat_grey() {
    let tints: Vec<f32> = texels()[..4 * WIDE * (ROWS - 1)]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|t| f32::from(t[0]))
        .collect();
    let mean = tints.iter().sum::<f32>() / tints.len() as f32;
    let square = |t: &f32| (t - mean) * (t - mean);
    let spread = (tints.iter().map(square).sum::<f32>() / tints.len() as f32).sqrt();
    assert!(spread > 6.0, "fur is flat: {spread} levels");
}
