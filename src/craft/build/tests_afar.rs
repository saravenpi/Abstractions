//! Tests of the recipes of a stone the home planet lacks: the Charge Beam is listed as a goal
//! once copper is known, says what to carry to learn it, and its hint names the worlds that
//! hold the stone.

use super::book::Book;
use super::catalog::{Blueprint, catalog};
use super::hint::hint;
use super::learn::{AFAR, Shelf, goal_words, key, shelf};
use crate::craft::matter::Mineral;
use crate::craft::pack::Pack;
use crate::universe::PlanetRecord;

/// Returns the recipe called `id`.
fn recipe(id: &str) -> &'static Blueprint {
    catalog().iter().find(|bp| bp.id == id).expect(id)
}

/// Every recipe listed from afar, and the recipe it waits for, is in the catalogue.
#[test]
fn the_recipes_from_afar_are_in_the_catalogue() {
    for (id, after) in AFAR {
        assert!(catalog().iter().any(|bp| bp.id == id), "{id}");
        assert!(catalog().iter().any(|bp| bp.id == after), "{after}");
    }
}

/// A new robot does not see the Charge Beam. Once the copper pickaxe is known it is a goal that
/// says to carry cryolite, and on an island home the hint of the cryolite names ice worlds.
/// Learnt, it is a recipe like any other.
#[test]
fn the_charge_beam_is_a_goal_once_copper_is_known() {
    let beam = recipe("charge_beam");
    let mut book = Book::default();
    assert_eq!(shelf(&book, beam), Shelf::Hidden);
    book.learnt.insert("pickaxe_copper".to_string());
    assert_eq!(shelf(&book, beam), Shelf::Goal);
    assert_eq!(shelf(&book, recipe("launcher")), Shelf::Hidden);
    let goal = goal_words(beam, &Pack::default());
    assert_eq!(goal, "Learn it: carry cryolite");
    let input = key(beam).expect("the key input");
    let said = hint(&input.need, Mineral::Basalt, Some(&PlanetRecord::TEMPERATE));
    assert!(said.words.contains("ice worlds"), "{}", said.words);
    book.learnt.insert("charge_beam".to_string());
    assert_eq!(shelf(&book, beam), Shelf::Known);
}
