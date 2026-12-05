//! Tests of the deeds of the mining branch: copper carried proves the ore, a copper pickaxe made
//! from it proves the copper pick, and the copper step of the quests says how a vein is found
//! without promising copper at a depth.

use super::pack::carried;
use crate::craft::Pack;
use crate::craft::build::catalog::catalog;
use crate::craft::build::catalog_craft::craft_blueprint;
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::journey::deed::Deed;
use crate::journey::quest::CHAIN;

/// Returns the level `pack` proves for `deed`.
fn proves(pack: &Pack, deed: Deed) -> u32 {
    let found = carried(pack).into_iter().find(|(other, _)| *other == deed);
    found.map_or(0, |(_, level)| level)
}

/// Copper proves an ore of tier 2 and no pick; the copper pickaxe made from it proves the pick
/// of tier 2.
#[test]
fn a_copper_pickaxe_proves_the_copper_pick() {
    let mut pack = Pack::default();
    let stick = Stuff::Wood(WoodKind::Stick);
    pack.add_stack(stick, WoodKind::Stick.material(), 3);
    let copper = Stuff::Mineral(Mineral::Copper);
    pack.add_stack(copper, Mineral::Copper.material(), 3);
    assert_eq!(
        (proves(&pack, Deed::Ore), proves(&pack, Deed::Pick)),
        (2, 0)
    );
    let bp = catalog().iter().find(|bp| bp.id == "pickaxe_copper");
    let bp = bp.expect("the copper pickaxe");
    craft_blueprint(bp, &mut pack, Mineral::Basalt, 1).expect("crafted");
    assert_eq!(proves(&pack, Deed::Pick), 2);
}

/// The three steps after the first tool climb the ladder in order. The copper step says to dig
/// pits and follow a coloured band, which holds whether the vein shows on the floor of a pit or
/// in the prompt, and names no depth: copper lies in veins, not under every spot.
#[test]
fn the_quest_climbs_the_ladder_after_the_first_tool() {
    let at = CHAIN.iter().position(|step| step.node == "first_tool");
    let at = at.expect("the first tool step");
    let next: Vec<_> = CHAIN[at + 1..at + 4].iter().map(|step| step.node).collect();
    assert_eq!(next, ["stone_pick", "copper", "copper_pick"]);
    let words = CHAIN[at + 2].words;
    assert!(words.contains("coloured band") && words.ends_with("copper"));
    assert!(
        !words.contains(" m down") && !words.contains("prompt"),
        "{words}"
    );
}
