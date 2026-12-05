//! Tests of a dull edge on an animal: a sword past the life of its edge glances off every part of
//! every species, bare hide included, and a maul never dulls.

use bevy::prelude::*;

use super::open::refused;
use crate::avatar::strike::stage::earth;
use crate::avatar::strike::{Held, landed};
use crate::craft::arms::form_of;
use crate::craft::build::{Blow, Figure};
use crate::craft::matter::Mineral;
use crate::fauna::rig::planet;

/// Returns the catalogue weapon of `figure` with a basalt head in the hand at Earth, every joint
/// of it having taken `blows` blows.
fn tool(figure: Figure, blows: u16) -> Held {
    let form = form_of(figure).expect("a weapon of the catalogue");
    let (mut recipe, materials) = form.made(Mineral::Basalt);
    recipe.wear.0 = [blows; 4];
    let build = recipe.design.build(&materials).expect("the weapon builds");
    Held::new(recipe, build, earth())
}

/// Returns the blow `held` lands at the middle of its blade.
fn swung(held: &Held) -> Blow {
    landed(held, [Vec3::ZERO, Vec3::NEG_Z], Vec3::NEG_Z * 0.5).0
}

/// A basalt sword cuts at 63 blows and is dull at 64. Dull, it lands the same energy and is
/// refused by every part of every species of the home planet; sharp, it cuts some of them.
#[test]
fn a_basalt_sword_past_its_life_glances_on_hide() {
    let (sharp, spent) = (tool(Figure::Blade, 63), tool(Figure::Blade, 64));
    assert!(!sharp.dull && spent.dull);
    let (keen, dull) = (swung(&sharp), swung(&spent));
    assert!(!keen.dull && dull.dull && keen.energy == dull.energy);
    let life = planet(true).2.expect("the home planet lives");
    let mut cut = 0;
    for species in &life.species {
        for index in 0..species.body.parts.len() {
            assert!(refused(species, index, &dull));
            cut += usize::from(!refused(species, index, &keen));
        }
    }
    assert!(cut > 0);
}

/// A maul lands a blow that is not dull and that no part refuses, however many blows it struck.
#[test]
fn a_maul_never_dulls() {
    let maul = tool(Figure::Maul, u16::MAX);
    let blow = swung(&maul);
    assert!(!maul.dull && !blow.dull);
    let life = planet(true).2.expect("the home planet lives");
    for species in &life.species {
        for index in 0..species.body.parts.len() {
            assert!(!refused(species, index, &blow));
        }
    }
}
