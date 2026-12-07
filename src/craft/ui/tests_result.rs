//! Tests of what the recipe panel says a recipe gives: the bars of a hand weapon and the defense
//! of an armour piece follow the ore chosen, a recipe of a plain stack shows none, and an edged
//! weapon says how many blows its edge lasts. A fitting shows its mass, power and heat, and a
//! mining laser or a collector how far it reaches.

use super::catalog_result::{edge_line, makes_heading, result_gauges, takes_ore};
use crate::craft::build::Figure;
use crate::craft::build::catalog::{Blueprint, BlueprintOutput, catalog};
use crate::craft::fit::Fitting;
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::called;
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

/// The panel of an edged weapon says the life of its edge for the ore chosen: 64 blows for a
/// basalt sword, more for a copper one. A maul, which never dulls, and an armour piece say none.
#[test]
fn an_edged_weapon_says_the_life_of_its_edge() {
    let place = earth();
    let sword = recipe(|out| matches!(out, BlueprintOutput::Melee(Figure::Blade)));
    let blows = |made: Mineral| {
        let line = edge_line(sword, made, &place).expect("a sword has an edge");
        let number = line.strip_prefix("Edge life: ")?.strip_suffix(" blows")?;
        number.parse::<f32>().ok()
    };
    let (basalt, copper) = (blows(Mineral::Basalt), blows(Mineral::Copper));
    assert!(
        basalt.is_some_and(|n| (63.0..=64.0).contains(&n)),
        "{basalt:?}"
    );
    assert!(copper > basalt, "{copper:?}");
    let maul = recipe(|out| matches!(out, BlueprintOutput::Melee(Figure::Maul)));
    assert_eq!(edge_line(maul, Mineral::Basalt, &place), None);
    let armor = recipe(|out| matches!(out, BlueprintOutput::Armor { .. }));
    assert_eq!(edge_line(armor, Mineral::Basalt, &place), None);
}

/// The heading over what a recipe makes names the ore only when the recipe takes one.
#[test]
fn the_makes_heading_names_the_ore_taken() {
    let (ore, plain): (Vec<&Blueprint>, Vec<&Blueprint>) =
        catalog().iter().partition(|bp| takes_ore(bp));
    let flint = called(&Stuff::Mineral(Mineral::Flint)).to_lowercase();
    assert_eq!(
        makes_heading(ore[0], Mineral::Flint),
        format!("Result in {flint}")
    );
    assert_eq!(makes_heading(plain[0], Mineral::Flint), "Result");
}

/// A fitting shows its mass, the power it draws and its heat before it is made: a radiator sheds
/// heat, and a cargo bay says the slots it opens.
#[test]
fn a_fitting_shows_its_budgets() {
    let place = earth();
    let made = |fitting: Fitting| {
        let bp = recipe(
            |out| matches!(out, BlueprintOutput::Stack { stuff: Stuff::Fitting(f), .. } if *f == fitting),
        );
        result_gauges(bp, Mineral::Flint, &place)
    };
    let radiator = made(Fitting::Radiator);
    let labels: Vec<&str> = radiator.iter().map(|bar| bar.label).collect();
    assert_eq!(labels, ["Mass", "Power", "Heat"]);
    assert_eq!(radiator[1].value, "400 W drawn");
    assert!(
        radiator[2].value.ends_with(" shed"),
        "{}",
        radiator[2].value
    );
    let bay = made(Fitting::CargoBay);
    assert_eq!(
        (bay[0].value.as_str(), bay[3].value.as_str()),
        ("1.2 t", "16 slots")
    );
}

/// The mining laser shows the power it draws, the heat it makes and how far it reaches; the
/// collector its reach too.
#[test]
fn a_laser_and_a_collector_show_their_reach() {
    let place = earth();
    let made = |fitting: Fitting| {
        let bp = recipe(
            |out| matches!(out, BlueprintOutput::Stack { stuff: Stuff::Fitting(f), .. } if *f == fitting),
        );
        result_gauges(bp, Mineral::Flint, &place)
    };
    let laser = made(Fitting::MiningLaser);
    let labels: Vec<&str> = laser.iter().map(|bar| bar.label).collect();
    assert_eq!(labels, ["Mass", "Power", "Heat", "Reach"]);
    assert_eq!(laser[1].value, "30 kW drawn");
    assert!(laser[2].value.ends_with(" made"), "{}", laser[2].value);
    assert_eq!(laser[3].share, 1.0);
    let collector = made(Fitting::Collector);
    assert_eq!(collector[3].value, "30 m");
}
