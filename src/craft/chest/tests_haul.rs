//! Tests of stowing a heap in the hold of a ship: it fills the stacks of its stuff first, then
//! empty slots, each to its stack, keeps to the cargo the hold has open, and weighs on the hold.

use abstractions_net::chest::{ChestItem, ITEM_STACK, PlaceableKind};

use super::{ChestWorld, haul, hold};
use crate::craft::fit::tune::BASE_CARGO;
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::Stack;
use crate::universe::BodyId;

/// Returns a heap of `units` stones of basalt.
fn basalt(units: u16) -> Stack {
    let stuff = Stuff::Mineral(Mineral::Basalt);
    Stack {
        stuff,
        material: Mineral::Basalt.material(),
        mass: f32::from(units) * stuff.unit_mass(),
    }
}

/// Returns a world with one empty hold, and its id.
fn hold_world() -> (ChestWorld, u64) {
    let mut world = ChestWorld::default();
    let placed = world
        .chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, PlaceableKind::Hold);
    let id = placed.expect("a hold").id;
    (world, id)
}

/// A slot of the same stuff is filled to its cap before an empty slot takes the rest; another
/// stuff is left alone.
#[test]
fn fill_tops_up_stacks_then_takes_empty_slots() {
    let item = |data: &[u8], count| {
        Some(ChestItem {
            kind: ITEM_STACK,
            count,
            data: data.to_vec(),
        })
    };
    let mut slots = vec![item(&[2], 5), item(&[1], 8), None, None];
    let left = haul::fill(&mut slots, (&[1], 10), 15);
    assert_eq!(left, 0);
    assert_eq!(slots[0], item(&[2], 5));
    assert_eq!(slots[1], item(&[1], 10));
    assert_eq!(slots[2], item(&[1], 10));
    assert_eq!(slots[3], item(&[1], 3));
    let mut full = vec![item(&[1], 10)];
    assert_eq!(haul::fill(&mut full, (&[1], 10), 4), 4);
}

/// A heap goes into the cargo of the hold and weighs on it; past the open cargo the rest stays
/// out, and the hold says beforehand how much it takes.
#[test]
fn a_heap_goes_into_the_open_cargo_only() {
    let (mut world, id) = hold_world();
    let small = basalt(12);
    assert_eq!(haul::takes(&world, id, &small), small.mass);
    assert_eq!(haul::stow(&mut world, id, &small), 0.0);
    let prop = world.chests.find(id).expect("the hold");
    let unit = Stuff::Mineral(Mineral::Basalt).unit_mass();
    assert!((hold::mass(prop) - 12.0 * unit).abs() < 1e-4);
    let cap = u32::from(Stuff::Mineral(Mineral::Basalt).stack());
    let room = BASE_CARGO as u32 * cap - 12;
    let huge = Stack {
        mass: (room + 7) as f32 * unit,
        ..small
    };
    assert!((haul::takes(&world, id, &huge) - room as f32 * unit).abs() < 1e-2);
    let left = haul::stow(&mut world, id, &huge);
    assert!((left - 7.0 * unit).abs() < 1e-3, "{left}");
    let prop = world.chests.find(id).expect("the hold");
    assert!(prop.slots[BASE_CARGO..].iter().all(Option::is_none));
}
