//! Tests of the words of the workshop catalog: the row of a recipe names what the pack lacks,
//! says how many it can make or that it needs a workbench, and the buttons say Make.

use super::catalog_panel::batch_words;
use super::catalog_ui::{filtered_recipes, lacking, standing};
use super::keys::RECIPE_BINDS;
use super::shelf::to_learn;
use crate::craft::build::catalog::{Blueprint, Category, catalog};
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::craft::pack::{Pack, called};
use crate::ui::{Icon, Tone};

/// Returns the recipe whose id is `id`.
fn recipe(id: &str) -> &'static Blueprint {
    let found = catalog().iter().find(|bp| bp.id == id);
    found.expect("a recipe of the catalog")
}

/// Returns the icon and the words of the row of `bp` for `pack`, away from a station when `locked`.
fn row(bp: &Blueprint, pack: &Pack, locked: bool) -> (Icon, String) {
    let (icon, _, words) = standing(bp, (pack, Mineral::Basalt, locked));
    (icon, words)
}

/// An empty pack says what the recipe needs by count and name, with the warning icon; one plank
/// short of two is almost there. Once it covers the recipe the row says how many it can make,
/// and away from a station that it needs a workbench.
#[test]
fn a_recipe_row_names_what_is_missing() {
    let (sticks, plank) = (recipe("sticks"), Stuff::Wood(WoodKind::Plank));
    let name = called(&plank).to_lowercase();
    let mut pack = Pack::default();
    assert_eq!(row(sticks, &pack, false).1, format!("Needs 2 {name}"));
    pack.add_stack(plank, WoodKind::Plank.material(), 1);
    let short = (Icon::Plus, format!("Almost: needs 1 {name}"));
    assert_eq!(row(sticks, &pack, false), short);
    pack.add_stack(plank, WoodKind::Plank.material(), 7);
    let ready = (Icon::Check, "Can make 4".to_string());
    assert_eq!(row(sticks, &pack, false), ready);
    let away = (Icon::Workshop, "Needs a workbench".to_string());
    assert_eq!(row(sticks, &pack, true), away);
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

/// The list opens on what can be made, hides what the book has not learnt, and ends on the next
/// pickaxe as a goal that says what to carry, then on how many recipes are left to learn.
#[test]
fn the_list_opens_on_what_can_be_made() {
    let mut pack = Pack::default();
    pack.add_stack(Stuff::Wood(WoodKind::Log), WoodKind::Log.material(), 1);
    let listed = filtered_recipes(Category::All, &pack, Mineral::Basalt);
    assert_eq!(listed.first().map(|bp| bp.id), Some("planks"));
    assert_eq!(listed.last().map(|bp| bp.id), Some("pickaxe_copper"));
    assert!(listed.iter().all(|bp| bp.id != "chest"));
    let goal = standing(recipe("pickaxe_copper"), (&pack, Mineral::Basalt, false));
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
