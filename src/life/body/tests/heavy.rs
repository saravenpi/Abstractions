//! Tests of the hide of a heavy land animal, of a body with no head and of pale marks: whatever
//! its tissue, a heavy animal on a skeleton wears a dull hide and never a wet gloss, a crystal body
//! stays glossy, wet tissue takes the hues of its planet, a slime grows no fur, and a pale mark is
//! a lighter tint of a dark hide, never white.

use bevy::math::Vec3;

use super::palette::toy;
use super::rig::{bone, value};
use crate::life::body::PartKind;
use crate::life::body::fine::zone::{BAND, Genes, Spot, colour, hsv, shown};
use crate::life::body::fine::{Cover, Look, wear};
use crate::life::{Plan, TissueKind};

/// Linear colour the main tissue of the largest animal of a planet is darkened to: a dusky pink.
const MAUVE: [f32; 3] = [0.28, 0.16, 0.18];

/// Most display saturation of the hide of a heavy animal.
const DULL: f32 = 0.37;

/// Most display brightness of a pale mark, and the most times that of its ground.
const PALE: (f32, f32) = (0.76, 1.8);

/// Degrees of slack on a hue turned to a colour and back.
const SLACK: f32 = 1.0;

/// The tissues that are wet on a small animal.
const SOFT: [TissueKind; 4] = [
    TissueKind::Gel,
    TissueKind::Resin,
    TissueKind::Gland,
    TissueKind::Crystal,
];

#[test]
fn the_soft_tissue_of_a_heavy_land_animal_is_a_dull_hide() {
    for kind in SOFT {
        let mut species = toy(3, 20_000.0, 0);
        species.tissues[0].kind = kind;
        species.tissues[0].colour = MAUVE;
        for index in 0..species.body.parts.len() {
            let cover = wear(&species, index);
            assert_ne!(cover, Some(Cover::Slick), "{kind:?}: part {index} is wet");
        }
        let genes = Genes::of(&Look::of(&species));
        let [hue, sat, _] = hsv(shown(genes.ground));
        let into = (hue - genes.family.0 + SLACK).rem_euclid(360.0);
        assert!(sat <= DULL, "{kind:?}: saturation {sat}");
        assert!(into <= BAND + 2.0 * SLACK, "{kind:?}: hue {hue}");
    }
}

#[test]
fn a_crystal_body_and_a_small_wet_one_stay_glossy_in_the_hues_of_their_planet() {
    let mut gem = toy(3, 20_000.0, 0);
    gem.plan = Plan::Crystalline;
    gem.tissues[0].kind = TissueKind::Crystal;
    let mut slug = toy(4, 0.5, 0);
    slug.tissues[0].kind = TissueKind::Gel;
    slug.tissues[0].colour = MAUVE;
    for species in [gem, slug] {
        assert_eq!(wear(&species, 0), Some(Cover::Slick));
        let genes = Genes::of(&Look::of(&species));
        let spot = Spot {
            at: Vec3::new(0.3, 9.0, 9.0),
            normal: Vec3::X,
            part: 0,
            along: 0.5,
        };
        let own = (species.tissues[0].colour, Cover::Slick);
        let tone = colour(&genes, &bone(PartKind::Torso, None), &spot, own, 0.0);
        let [hue, sat, _] = hsv(shown(tone));
        let into = (hue - genes.family.0 + SLACK).rem_euclid(360.0);
        assert!(sat < 0.03 || into <= BAND + 2.0 * SLACK, "hue {hue}");
    }
}

#[test]
fn a_body_with_no_head_and_no_tail_grows_no_fur() {
    for plan in [Plan::Amorphous, Plan::Radial] {
        for kind in [TissueKind::Gel, TissueKind::Fibre, TissueKind::Hide] {
            let mut species = toy(5, 40.0, 0);
            species.plan = plan;
            species.tolerance.cold = 240.0;
            species.tissues[0].kind = kind;
            for index in 0..species.body.parts.len() {
                let cover = wear(&species, index);
                assert_ne!(cover, Some(Cover::Fur), "{plan:?} {kind:?}: part {index}");
            }
        }
    }
}

#[test]
fn a_pale_mark_is_a_lighter_tint_of_a_dark_hide() {
    let mut pale = 0;
    for pick in 0..14 {
        for index in 0..24 {
            let genes = Genes::of(&Look::of(&toy(index, 30.0, pick)));
            let (ground, mark) = (value(genes.ground), value(genes.mark));
            if mark <= ground {
                continue;
            }
            pale += 1;
            assert!(mark <= PALE.0, "a mark of {mark} on {ground}");
            assert!(mark <= PALE.1 * ground, "a mark of {mark} on {ground}");
        }
    }
    assert!(pale > 0, "no hide is dark enough for pale marks");
}
