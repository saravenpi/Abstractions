//! How a recipe is learnt: by carrying its key material. The key is the rarest input of the
//! recipe: a part of an animal, then a named stone, then any of a few stones, then powder or a
//! made thing. A recipe of wood alone, and a recipe made by hand, is known from the start.
//!
//! The next rung of the mining ladder is listed before it is learnt, as a goal: the player sees
//! which pickaxe comes next and what to carry to learn it.

use super::book::Book;
use super::catalog::{Blueprint, Ingredient, IngredientNeed, catalog};
use super::catalog_craft::{ingredient_have, ingredient_sample};
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::Pack;

/// The rungs of the mining ladder, lowest first: each pickaxe of a rung is made of what a
/// pickaxe of the rung under it breaks.
pub const LADDER: [&[&str]; 5] = [
    &["pickaxe_basalt", "pickaxe_flint"],
    &["pickaxe_copper"],
    &["pickaxe_siderite"],
    &["pickaxe_corundum"],
    &["pickaxe_moissanite", "pickaxe_lonsdaleite"],
];

/// Where a recipe stands on the list of the workshop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shelf {
    /// Learnt or known from the start: listed.
    Known,
    /// Not learnt yet, the next rung of a ladder: listed as a goal.
    Goal,
    /// Not learnt yet: not listed.
    Hidden,
}

/// Returns how rare an input is, from 0 for wood to 4 for a part of an animal.
fn rank(need: &IngredientNeed) -> u8 {
    match need {
        IngredientNeed::Exact(Stuff::Wood(_)) => 0,
        IngredientNeed::AnyCharge | IngredientNeed::Exact(Stuff::Charge(_)) => 1,
        IngredientNeed::Exact(
            Stuff::Placeable(_) | Stuff::Bullet(_) | Stuff::Round(..) | Stuff::Backpack(_),
        ) => 1,
        IngredientNeed::ChosenMineral | IngredientNeed::AnyMineral { .. } => 2,
        IngredientNeed::Exact(Stuff::Mineral(_)) => 3,
        IngredientNeed::AnyHide
        | IngredientNeed::AnyPart { .. }
        | IngredientNeed::Exact(Stuff::Tissue { .. }) => 4,
    }
}

/// Returns the key input of `bp`: its rarest input, the first of the rarest, or nothing for a
/// recipe of wood alone.
pub fn key(bp: &Blueprint) -> Option<&'static Ingredient> {
    bp.inputs
        .iter()
        .rev()
        .max_by_key(|input| rank(&input.need))
        .filter(|input| rank(&input.need) > 0)
}

/// Returns true when `pack` holds anything that meets `need`: any stone for the ore chosen.
fn holds(pack: &Pack, need: &IngredientNeed) -> bool {
    match need {
        IngredientNeed::ChosenMineral => Mineral::ALL
            .iter()
            .any(|m| pack.count_of(&Stuff::Mineral(*m)) > 0),
        _ => ingredient_have(pack, need, Mineral::Basalt) > 0,
    }
}

/// Returns true when `book` knows `bp`: learnt, made by hand or of wood alone.
pub fn knows(book: &Book, bp: &Blueprint) -> bool {
    bp.by_hand() || key(bp).is_none() || book.learnt.contains(bp.id)
}

/// Returns where `bp` stands on the list for `book`: known, the next rung of the ladder above a
/// known one, or hidden.
pub fn shelf(book: &Book, bp: &Blueprint) -> Shelf {
    if knows(book, bp) {
        return Shelf::Known;
    }
    let rung = LADDER.iter().position(|ids| ids.contains(&bp.id));
    let below = rung.and_then(|at| at.checked_sub(1)).map(|at| LADDER[at]);
    let known = |id: &&str| catalog().iter().any(|b| b.id == *id && knows(book, b));
    match below.is_some_and(|ids| ids.iter().any(known)) {
        true => Shelf::Goal,
        false => Shelf::Hidden,
    }
}

/// Returns the recipes `book` does not know whose key material `pack` holds.
pub fn fresh(book: &Book, pack: &Pack) -> Vec<&'static Blueprint> {
    catalog()
        .iter()
        .filter(|bp| !knows(book, bp))
        .filter(|bp| key(bp).is_some_and(|input| holds(pack, &input.need)))
        .collect()
}

/// Returns how many recipes `book` hides: neither known nor a goal.
pub fn hidden(book: &Book) -> usize {
    catalog()
        .iter()
        .filter(|bp| shelf(book, bp) == Shelf::Hidden)
        .count()
}

/// Returns what a goal says in place of its needs: "Learn it: carry copper".
pub fn goal_words(bp: &Blueprint, pack: &Pack) -> String {
    let name = key(bp).map_or(String::new(), |input| {
        ingredient_sample(&input.need, pack, Mineral::Basalt).0
    });
    format!("Learn it: carry {}", name.to_lowercase())
}
