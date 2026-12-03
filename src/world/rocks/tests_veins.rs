//! Tests of the veins: the hint of every mineral says where the rules place it, and every vein can
//! turn up, the rarest least.

use super::Mineral;
use super::stage::worlds;
use super::veins::class_word;
use crate::universe::PlanetClass;

/// Checks that the dig part of the hint of `mineral` names the depth its seam starts at and exactly
/// the worlds it lies under, and that the seam is struck there.
fn check_seam(mineral: Mineral, hint: &str, (start, on): (f32, &[PlanetClass])) {
    let dig = hint.split("Dig >= ").nth(1).unwrap_or("");
    assert!(
        dig.starts_with(&format!("{start:.1}m on ")),
        "{mineral:?}: {hint}"
    );
    for world in worlds() {
        let lies = on.contains(&world.class);
        let named = dig.contains("any solid world") || dig.contains(class_word(world.class));
        assert_eq!(named, lies, "{mineral:?} {:?}: {hint}", world.class);
        let struck = mineral.mined_on(&world, start);
        assert_eq!(
            struck,
            lies || mineral.lies_on(&world),
            "{mineral:?} {:?}",
            world.class
        );
    }
}

/// The hint of a seam names its depth and its worlds; a stone found only where it crops out is told
/// to be broken there, and crops out on some world; no hint speaks of a temperate world, which no
/// rule knows.
#[test]
fn every_hint_matches_the_rules_that_place_the_mineral() {
    for mineral in Mineral::ALL {
        let hint = mineral.where_found();
        assert!(
            !hint.is_empty() && !hint.contains("temperate"),
            "{mineral:?}: {hint}"
        );
        match mineral.seam() {
            Some(seam) => check_seam(mineral, &hint, seam),
            None => {
                assert!(
                    hint.starts_with("Break it on ") && !hint.contains("Dig"),
                    "{hint}"
                );
                assert!(
                    worlds().iter().any(|world| mineral.lies_on(world)),
                    "{mineral:?}"
                );
            }
        }
    }
}

/// Every mineral can turn up in a vein, the deep crystals rarer than common rock.
#[test]
fn every_vein_can_turn_up_and_the_deepest_are_rarest() {
    for mineral in Mineral::ALL {
        assert!(mineral.rarity() > 0.0, "{mineral:?}");
    }
    assert!(Mineral::Lonsdaleite.rarity() < Mineral::Corundum.rarity());
    assert!(Mineral::Corundum.rarity() < Mineral::Copper.rarity());
    assert!(Mineral::Copper.rarity() < Mineral::Basalt.rarity());
}
