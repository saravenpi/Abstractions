//! Tests of the hints written for the planet underfoot: a stone says it lies on the rocks here, or
//! from how deep its veins run here from the one table that places it, or that it is not on this
//! world; a made ingredient names the recipe that makes it.

use super::catalog::{IngredientNeed, catalog, missing_hint};
use super::hint::{hint, maker};
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::universe::PlanetClass;
use crate::world::rocks::Lode;
use crate::world::rocks::stage::worlds;

/// On every class of world each stone is told as the table places it: a stone of the rocks to
/// break with the pick key, veins from the depth of its seam to dig for with it, or not on this
/// world. No seam is told as lying under the spot.
#[test]
fn every_stone_is_told_as_the_tables_place_it() {
    for world in worlds() {
        for stone in Mineral::ALL {
            let said = hint(
                &IngredientNeed::Exact(Stuff::Mineral(stone)),
                stone,
                Some(&world),
            );
            let lode = stone.lode(&world);
            match lode {
                Lode::Rocks => assert!(said.words.contains("rocks here") && said.pick),
                Lode::Seam(down) => {
                    assert_eq!(stone.seam().map(|(start, _)| start), Some(down));
                    let veins = format!("In veins from {down:.1} m down: dig to a coloured band");
                    assert!(
                        said.words.starts_with(&veins) && said.pick,
                        "{}",
                        said.words
                    );
                    assert!(!said.words.contains("here"), "{}", said.words);
                }
                Lode::Away => assert!(said.words.starts_with("Not on this world") && !said.pick),
            }
            assert!(said.maker.is_none(), "{stone:?}");
        }
    }
}

/// Copper runs in veins from 0.6 m down on a desert world; cryolite lies only under ice worlds, so a desert
/// says it is not here.
#[test]
fn a_desert_names_copper_here_and_not_cryolite() {
    let desert = worlds()
        .into_iter()
        .find(|w| w.class == PlanetClass::Desert);
    let desert = desert.expect("a desert world");
    let copper = hint(
        &IngredientNeed::Exact(Stuff::Mineral(Mineral::Copper)),
        Mineral::Basalt,
        Some(&desert),
    );
    assert!(
        copper.words == "In veins from 0.6 m down: dig to a coloured band the prompt names, with",
        "{}",
        copper.words
    );
    let cryolite = Stuff::Mineral(Mineral::Cryolite);
    let away = hint(
        &IngredientNeed::Exact(cryolite),
        Mineral::Basalt,
        Some(&desert),
    );
    assert!(
        away.words.starts_with("Not on this world."),
        "{}",
        away.words
    );
}

/// Every ingredient of the catalogue that is itself made names a recipe of the catalogue that
/// makes it, sticks the sticks recipe; with no planet known a stone keeps its old hint.
#[test]
fn a_made_ingredient_names_its_recipe() {
    let sticks = IngredientNeed::Exact(Stuff::Wood(WoodKind::Stick));
    assert_eq!(maker(&sticks).map(|bp| bp.id), Some("sticks"));
    assert_eq!(
        maker(&IngredientNeed::AnyCharge).map(|bp| bp.id),
        Some("spark_powder")
    );
    for bp in catalog() {
        for input in bp.inputs {
            let made = match input.need {
                IngredientNeed::Exact(Stuff::Wood(WoodKind::Log) | Stuff::Mineral(_)) => false,
                IngredientNeed::Exact(Stuff::Tissue { .. }) => false,
                IngredientNeed::Exact(_) | IngredientNeed::AnyCharge => true,
                _ => false,
            };
            assert_eq!(
                maker(&input.need).is_some(),
                made,
                "{} {:?}",
                bp.id,
                input.need
            );
        }
    }
    let flint = IngredientNeed::Exact(Stuff::Mineral(Mineral::Flint));
    assert_eq!(
        hint(&flint, Mineral::Basalt, None).words,
        missing_hint(&flint, Mineral::Basalt)
    );
}
