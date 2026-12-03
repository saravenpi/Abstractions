//! The order of the recipe list, so the first screen points somewhere: what the pack can make
//! first, then what lacks one kind of thing, then the rest, then the goals still to learn. Equal
//! recipes keep the order of the catalogue.

use super::catalog::Blueprint;
use super::catalog_craft::{ingredient_have, max_craftable};
use super::learn::{Shelf, shelf};
use crate::craft::matter::Mineral;
use crate::craft::pack::Pack;

/// Returns how many of the inputs of `bp` the pack holds too few of, with the ore `chosen`.
pub fn short(bp: &Blueprint, pack: &Pack, chosen: Mineral) -> usize {
    bp.inputs
        .iter()
        .filter(|input| ingredient_have(pack, &input.need, chosen) < u32::from(input.count))
        .count()
}

/// Returns true when `bp` lacks one kind of thing only and the pack already holds some of what
/// it takes: one more find and it can be made.
pub fn almost(bp: &Blueprint, pack: &Pack, chosen: Mineral) -> bool {
    let started = bp
        .inputs
        .iter()
        .any(|input| ingredient_have(pack, &input.need, chosen) > 0);
    started && short(bp, pack, chosen) == 1
}

/// Returns the place of `bp` on the list: 0 for what can be made, 1 for almost, 2 for the rest,
/// 3 for a goal still to learn.
pub fn place(bp: &Blueprint, pack: &Pack, chosen: Mineral) -> u8 {
    if shelf(&pack.book, bp) == Shelf::Goal {
        return 3;
    }
    match (
        max_craftable(bp, pack, chosen) > 0,
        almost(bp, pack, chosen),
    ) {
        (true, _) => 0,
        (false, true) => 1,
        (false, false) => 2,
    }
}
