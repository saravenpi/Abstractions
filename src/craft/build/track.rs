//! The tracked recipe: the one recipe the player gathers for, kept in the book. Its lines say
//! what the pack has of what one craft needs, a pick-up of one of them says how far it got, and
//! once every line is met the recipe is ready.

use super::catalog::{Blueprint, IngredientNeed, catalog};
use super::catalog_craft::{ingredient_have, ingredient_sample, max_craftable};
use crate::craft::matter::Mineral;
use crate::craft::pack::{Pack, called};

/// One line of the tracker: an ingredient, what the pack has of it and what one craft takes.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// What the ingredient is.
    pub need: IngredientNeed,
    /// Its name, as the workshop shows it.
    pub name: String,
    /// The units the pack holds, at most what one craft takes.
    pub have: u32,
    /// The units one craft takes.
    pub count: u32,
}

impl Line {
    /// Returns true once the pack holds all one craft takes of it.
    pub fn met(&self) -> bool {
        self.have >= self.count
    }
}

/// Returns the recipe the book of `pack` tracks, or nothing. A tracked id that is no recipe
/// any more is nothing tracked.
pub fn tracked(pack: &Pack) -> Option<&'static Blueprint> {
    let id = pack.book.tracked.as_deref()?;
    catalog().iter().find(|bp| bp.id == id)
}

/// Returns the lines of `bp` for `pack`, with the ore `chosen`, in the order of its inputs.
pub fn lines(bp: &Blueprint, pack: &Pack, chosen: Mineral) -> Vec<Line> {
    let line = |input: &super::catalog::Ingredient| {
        let count = u32::from(input.count);
        let have = ingredient_have(pack, &input.need, chosen).min(count);
        let (name, _) = ingredient_sample(&input.need, pack, chosen);
        Line {
            need: input.need,
            name,
            have,
            count,
        }
    };
    bp.inputs.iter().map(line).collect()
}

/// Returns true when the pack holds all `bp` needs for one craft.
pub fn ready(bp: &Blueprint, pack: &Pack, chosen: Mineral) -> bool {
    max_craftable(bp, pack, chosen) > 0
}

/// Returns what a pick-up of the stuff called `picked` adds to its toast while a recipe is
/// tracked that needs it: "3 of 3 for Copper pickaxe". Nothing for a stuff it does not need.
pub fn gain(pack: &Pack, picked: &str, chosen: Mineral) -> Option<String> {
    let bp = tracked(pack)?;
    let named = |line: &Line| {
        let (_, sample) = ingredient_sample(&line.need, pack, chosen);
        called(&sample).eq_ignore_ascii_case(picked)
    };
    let line = lines(bp, pack, chosen).into_iter().find(named)?;
    Some(format!("{} of {} for {}", line.have, line.count, bp.name))
}

/// Returns the words of the toast that says the tracked `bp` is ready: its name, and where it
/// is made, with a `{}` where the key that opens the pack goes for a recipe made by hand.
pub fn ready_words(bp: &Blueprint) -> (String, &'static str) {
    let title = format!("{} is ready", bp.name);
    match bp.by_hand() {
        true => (title, "Make it by hand: press {} and open the Workshop"),
        false => (title, "Make it at a workbench"),
    }
}
