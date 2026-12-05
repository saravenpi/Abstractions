//! Tests of what the recipe panel says a recipe gives: the bars of a hand weapon and the defense
//! of an armour piece follow the ore chosen, and a recipe of a plain stack shows none.

use super::catalog_result::result_gauges;
use crate::craft::build::catalog::{Blueprint, BlueprintOutput, catalog};
use crate::craft::matter::Mineral;
use crate::craft::stage::earth;

/// Returns the first recipe of the catalogue whose output `fits`.
fn recipe(fits: impl Fn(&BlueprintOutput) -> bool) -> &'static Blueprint {
    let found = catalog().iter().find(|bp| fits(&bp.output));
    found.expect("the catalogue has such a recipe")
}

/// A hand weapon shows the four bars the pack draws for a made one, and a head of another ore
/// changes them; an armour piece shows its defense in percent, higher for a stronger ore; a
/// recipe that makes a stack shows nothing.
#[test]
fn the_result_of_a_recipe_follows_the_ore_chosen() {
    let place = earth();
    let melee = recipe(|out| matches!(out, BlueprintOutput::Melee(_)));
    let flint = result_gauges(melee, Mineral::Flint, &place);
    let labels: Vec<&str> = flint.iter().map(|bar| bar.label).collect();
    assert_eq!(
        (labels[0], labels[1], labels[3]),
        ("Reach", "Mass", "Swing")
    );
    assert_ne!(flint, result_gauges(melee, Mineral::Osmium, &place));
    let armor = recipe(|out| {
        matches!(
            out,
            BlueprintOutput::Armor {
                shielded: false,
                ..
            }
        )
    });
    let basalt = result_gauges(armor, Mineral::Basalt, &place);
    let corundum = result_gauges(armor, Mineral::Corundum, &place);
    assert_eq!((basalt.len(), basalt[0].label), (1, "Defense"));
    assert!(basalt[0].value.ends_with('%') && corundum[0].share > basalt[0].share);
    let stack = recipe(|out| matches!(out, BlueprintOutput::Stack { .. }));
    assert!(result_gauges(stack, Mineral::Flint, &place).is_empty());
}
