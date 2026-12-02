//! Tests of the words of the workshop catalog: the row of a recipe names what the pack lacks,
//! says how many it can make or that it needs a workbench, and the buttons say Make.

use super::catalog_panel::batch_words;
use super::catalog_ui::{lacking, standing};
use super::keys::RECIPE_BINDS;
use crate::craft::build::catalog::{Blueprint, catalog};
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

/// A pack one plank short of two says so by count and name, with the warning icon. Once it
/// covers the recipe the row says how many it can make, and away from a station that it needs a
/// workbench.
#[test]
fn a_recipe_row_names_what_is_missing() {
    let (sticks, plank) = (recipe("sticks"), Stuff::Wood(WoodKind::Plank));
    let name = called(&plank).to_lowercase();
    let mut pack = Pack::default();
    assert_eq!(row(sticks, &pack, false).1, format!("Needs 2 {name}"));
    pack.add_stack(plank, WoodKind::Plank.material(), 1);
    let short = (Icon::Danger, format!("Needs 1 {name}"));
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
    let both = format!("Needs 8 {name}, 2 basalt, copper or ironstone");
    assert_eq!(lacking(chest, &pack, Mineral::Basalt), both);
    pack.add_stack(plank, WoodKind::Plank.material(), 8);
    let one = "Needs 2 basalt, copper or ironstone";
    assert_eq!(lacking(chest, &pack, Mineral::Basalt), one);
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
