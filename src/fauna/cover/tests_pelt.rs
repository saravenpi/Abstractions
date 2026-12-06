//! Tests of the hide materials: every covering has one, opaque and white with the finish of its
//! covering, its relief reads at the resolution of the game, and the shells of fur are cut.

use bevy::pbr::MaterialExtension;
use bevy::prelude::*;

use super::pelt::{Tufts, hide, tufts};
use super::tune::{FUR_KIND, SMOOTH_KIND, TUFT_KIND};
use super::{Covers, HideMaterial, TuftMaterial, finish, relief};
use crate::life::body::fine::Cover;

/// The coverings whose hide shows a pattern.
const PATTERNED: [Cover; 5] = [
    Cover::Fur,
    Cover::Scales,
    Cover::Skin,
    Cover::Shell,
    Cover::Horn,
];

#[test]
fn every_hide_material_is_opaque_and_white_with_its_finish() {
    for cover in Cover::ALL {
        let made = hide(cover);
        assert_eq!(made.base.alpha_mode, AlphaMode::Opaque, "{cover:?}");
        assert_eq!(made.base.base_color, Color::WHITE, "{cover:?}");
        assert!(made.base.base_color_texture.is_none(), "{cover:?}");
        assert_eq!(made.base.perceptual_roughness, finish(cover).rough);
        assert_eq!(made.extension.look.x, relief(cover).kind, "{cover:?}");
    }
}

#[test]
fn every_pattern_reads_at_the_resolution_of_the_game() {
    let mut kinds: Vec<f32> = PATTERNED.iter().map(|c| relief(*c).kind).collect();
    kinds.dedup();
    assert_eq!(
        kinds.len(),
        PATTERNED.len(),
        "two coverings share a pattern"
    );
    for cover in PATTERNED {
        let relief = relief(cover);
        assert!((0.1..=0.25).contains(&relief.step), "{cover:?} tone step");
        assert!(relief.depth > 0.0, "{cover:?} is flat");
        assert!(relief.mottle > 0.0 && relief.mottle <= 0.12, "{cover:?}");
    }
    let slick = relief(Cover::Slick);
    assert_eq!(
        (slick.kind, slick.depth, slick.step),
        (SMOOTH_KIND, 0.0, 0.0)
    );
    assert_eq!(relief(Cover::Eye).mottle, 0.0, "an eye is even");
}

#[test]
fn the_shells_of_fur_are_cut_and_share_the_finish_of_fur() {
    let made = tufts();
    assert!(matches!(made.base.alpha_mode, AlphaMode::Mask(_)));
    assert_eq!(made.extension.look.x, TUFT_KIND);
    assert_ne!(TUFT_KIND, FUR_KIND);
    assert_eq!(made.base.perceptual_roughness, finish(Cover::Fur).rough);
}

#[test]
fn each_hide_material_is_made_once() {
    let mut hides = Assets::<HideMaterial>::default();
    let mut furs = Assets::<TuftMaterial>::default();
    let mut covers = Covers::default();
    let first = covers.hide(Cover::Scales, &mut hides);
    let again = covers.hide(Cover::Scales, &mut hides);
    let other = covers.hide(Cover::Fur, &mut hides);
    assert_eq!(first, again);
    assert_ne!(first, other);
    assert_eq!(hides.len(), 2);
    assert_eq!(covers.tufts(&mut furs), covers.tufts(&mut furs));
    assert_eq!(furs.len(), 1);
}

/// The shells of fur stay out of the prepasses, and their pipeline strips the reads of the prepasses through
/// the shared [`crate::render::own_shading`], so fur is lit by its own normal, not by the ground behind it.
#[test]
fn fur_reads_nothing_of_the_prepasses() {
    assert!(!Tufts::enable_prepass());
    assert!(include_str!("pelt.rs").contains("own_shading(descriptor);"));
}
