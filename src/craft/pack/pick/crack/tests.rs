//! Tests of cracks: harder stone takes more blows and cracks slower, a crack breaks on its last blow
//! and is gone, three idle seconds forget it, a blow elsewhere starts another, and the work on a
//! pit shows as a crack.

use bevy::math::DVec3;

use super::{Crack, Spot, blows_to_break, outer_of};
use crate::audio::Outer;
use crate::craft::matter::Mineral;
use crate::world::rocks::RockId;

/// Returns the stages a crack on `mineral` shows after each blow, up to the one that breaks it,
/// struck with no tier to spare.
fn stages(mineral: Mineral) -> Vec<u8> {
    let need = blows_to_break(mineral.material().hardness, 0);
    let mut crack = Crack::default();
    let mut seen = Vec::new();
    while !crack.strike((Spot::Rock(RockId(1)), DVec3::ZERO), need) {
        seen.push(crack.stage());
    }
    seen
}

/// Soft galena breaks in fewer blows than basalt, and basalt in fewer than corundum, which shows all
/// three stages before it breaks; after one blow the softer stone is cracked further.
#[test]
fn stages_advance_by_hardness() {
    let soft = stages(Mineral::Galena);
    let mid = stages(Mineral::Basalt);
    let hard = stages(Mineral::Corundum);
    assert!(
        soft.len() < mid.len() && mid.len() < hard.len(),
        "{soft:?} {mid:?} {hard:?}"
    );
    assert_eq!(hard, vec![1, 2, 3]);
    assert!(soft[0] > hard[0], "{soft:?} {hard:?}");
    assert!(blows_to_break(9.0, 2) < blows_to_break(9.0, 0));
    assert_eq!(blows_to_break(10.0, 9), 1);
}

/// The blow that breaks a crack says so once and leaves no crack.
#[test]
fn the_last_blow_breaks_and_clears() {
    let mut crack = Crack::default();
    let rock = (Spot::Rock(RockId(3)), DVec3::ZERO);
    assert!(!crack.strike(rock, 2));
    assert_eq!(crack.on, Some(Spot::Rock(RockId(3))));
    assert!(crack.strike(rock, 2));
    assert_eq!(crack, Crack::default());
}

/// Three seconds without a blow forget the crack; a blow on another rock, or on the ground far from
/// the crack, starts again from the first stage.
#[test]
fn idle_or_elsewhere_starts_over() {
    let mut crack = Crack::default();
    let face = (Spot::Face, DVec3::ZERO);
    crack.strike(face, 4);
    crack.age(2.9);
    assert_eq!(crack.blows, 1);
    crack.age(0.2);
    assert_eq!(crack, Crack::default());
    crack.strike(face, 4);
    crack.strike((Spot::Face, DVec3::new(0.5, 0.0, 0.0)), 4);
    assert_eq!(crack.blows, 2);
    crack.strike((Spot::Face, DVec3::new(2.0, 0.0, 0.0)), 4);
    assert_eq!(crack.blows, 1);
    crack.strike((Spot::Rock(RockId(9)), DVec3::ZERO), 4);
    assert_eq!((crack.blows, crack.on), (1, Some(Spot::Rock(RockId(9)))));
}

/// Quartz and corundum ring as crystal, basalt and ores as stone.
#[test]
fn crystals_ring_apart_from_stone() {
    assert_eq!(outer_of(Mineral::Quartz), Outer::Crystal);
    assert_eq!(outer_of(Mineral::Corundum), Outer::Crystal);
    assert_eq!(outer_of(Mineral::Basalt), Outer::Stone);
    assert_eq!(outer_of(Mineral::Cobaltite), Outer::Stone);
}

/// The work done on a pit shows as the stage of a crack on the face, and the blow that opens the
/// pit leaves no crack.
#[test]
fn a_pit_shows_its_work_as_a_crack() {
    let mut crack = Crack::default();
    crack.mark(DVec3::X, 0.1);
    assert_eq!((crack.stage(), crack.on), (1, Some(Spot::Face)));
    crack.mark(DVec3::X, 0.5);
    assert_eq!(crack.stage(), 2);
    crack.mark(DVec3::X, 0.9);
    assert_eq!(crack.stage(), 3);
    crack.mark(DVec3::X, 1.0);
    assert_eq!(crack, Crack::default());
}
