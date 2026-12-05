//! Tests of the words of the recipe catalog: the centre names what the pack lacks or says how
//! many it can make, a row says it in a word, the guide lists the goals, and the buttons say Make.

use super::bench::Listing;
use super::catalog_panel::batch_words;
use super::catalog_ui::{filtered_recipes, lacking, standing};
use super::keys::RECIPE_BINDS;
use super::shelf::{row_fact, row_name, to_learn};
use crate::craft::build::catalog::{Blueprint, Category, catalog};
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::craft::pack::{Pack, called};
use crate::ui::{Icon, Tone};

/// Returns the recipe whose id is `id`.
fn recipe(id: &str) -> &'static Blueprint {
    let found = catalog().iter().find(|bp| bp.id == id);
    found.expect("a recipe of the catalog")
}

/// Returns the icon and the words of where `bp` stands for `pack`, as the centre says it.
fn row(bp: &Blueprint, pack: &Pack) -> (Icon, String) {
    let (icon, _, words) = standing(bp, (pack, Mineral::Basalt));
    (icon, words)
}

/// An empty pack says what the recipe needs by count and name, with the warning icon; one plank
/// short of two is almost there. Once it covers the recipe the centre says how many it can make.
#[test]
fn the_centre_names_what_is_missing() {
    let (sticks, plank) = (recipe("sticks"), Stuff::Wood(WoodKind::Plank));
    let name = called(&plank).to_lowercase();
    let mut pack = Pack::default();
    assert_eq!(row(sticks, &pack).1, format!("Needs 2 {name}"));
    pack.add_stack(plank, WoodKind::Plank.material(), 1);
    let short = (Icon::Plus, format!("Almost: needs 1 {name}"));
    assert_eq!(row(sticks, &pack), short);
    pack.add_stack(plank, WoodKind::Plank.material(), 7);
    let ready = (Icon::Check, "Can make 4".to_string());
    assert_eq!(row(sticks, &pack), ready);
}

/// A recipe short of two ingredients names both, each with how many more it takes, and one it
/// has enough of is left out.
#[test]
fn every_missing_ingredient_is_named() {
    let (chest, plank) = (recipe("chest"), Stuff::Wood(WoodKind::Plank));
    let name = called(&plank).to_lowercase();
    let mut pack = Pack::default();
    let both = format!("Needs 8 {name}, 2 copper");
    assert_eq!(lacking(chest, &pack, Mineral::Basalt), both);
    pack.add_stack(plank, WoodKind::Plank.material(), 8);
    let one = "Needs 2 copper";
    assert_eq!(lacking(chest, &pack, Mineral::Basalt), one);
}

/// The guide opens on what can be made, hides what the book has not learnt, and ends on the next
/// pickaxe as a goal that says what to carry, then on how many recipes are left to learn.
#[test]
fn the_list_opens_on_what_can_be_made() {
    let mut pack = Pack::default();
    pack.add_stack(Stuff::Wood(WoodKind::Log), WoodKind::Log.material(), 1);
    let listed = filtered_recipes(Listing::Guide, Category::All, &pack, Mineral::Basalt);
    assert_eq!(listed.first().map(|bp| bp.id), Some("planks"));
    assert_eq!(listed.last().map(|bp| bp.id), Some("pickaxe_copper"));
    assert!(listed.iter().all(|bp| bp.id != "chest"));
    let goal = standing(recipe("pickaxe_copper"), (&pack, Mineral::Basalt));
    let carry = "Learn it: carry copper".to_string();
    assert_eq!(goal, (Icon::Star, Tone::Muted, carry));
    let left = to_learn(&pack).expect("recipes are left");
    assert!(
        left.ends_with("to learn. Carry a new material to learn what it makes."),
        "{left}"
    );
}

/// The buttons of a recipe say Make, as the tools do: "Make", "Make 5" and "Make all" with how
/// many the pack covers. Making one is the primary action, and a button the pack does not cover
/// is dimmed.
#[test]
fn the_buttons_of_a_recipe_say_make() {
    let said = |most| RECIPE_BINDS.map(|bind| batch_words(&bind, most).0);
    assert_eq!(said(12), ["Make", "Make 5", "Make all (12)"]);
    assert_eq!(said(0), ["Make", "Make 5", "Make all (0)"]);
    let tones = |most| RECIPE_BINDS.map(|bind| batch_words(&bind, most).1);
    assert_eq!(tones(12), [Tone::Accent, Tone::Plain, Tone::Plain]);
    assert_eq!(tones(3), [Tone::Accent, Tone::Muted, Tone::Plain]);
    assert_eq!(tones(0), [Tone::Muted; 3]);
}

/// A row of the list says on one line how many the pack makes, "Missing" when it lacks a part, and
/// "Goal" for a recipe still to learn.
#[test]
fn a_recipe_row_says_its_fact_in_a_word() {
    let (sticks, plank) = (recipe("sticks"), Stuff::Wood(WoodKind::Plank));
    let mut pack = Pack::default();
    assert_eq!(row_fact(sticks, (&pack, Mineral::Basalt)), "Missing");
    pack.add_stack(plank, WoodKind::Plank.material(), 8);
    assert_eq!(row_fact(sticks, (&pack, Mineral::Basalt)), "4");
    let goal = recipe("pickaxe_copper");
    assert_eq!(row_fact(goal, (&pack, Mineral::Basalt)), "Goal");
}

/// The centre names how many a recipe of more than one makes, as "Sticks, makes 4"; a recipe of
/// one is named alone. A row shows the bare name, which fits its one line.
#[test]
fn the_centre_names_how_many_a_recipe_makes() {
    let sticks = recipe("sticks");
    assert!(row_name(sticks).starts_with(&format!("{}, makes ", sticks.name)));
    let pickaxe = recipe("pickaxe_copper");
    assert_eq!(row_name(pickaxe), pickaxe.name);
}
