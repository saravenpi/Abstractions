//! Tests of the order a pick-up fills the pack in, as in Minecraft: onto stacks of the same stuff
//! first, hotbar first, then the first empty hotbar slot, then the first empty pack slot.

use super::*;
use crate::craft::matter::Mineral;
use crate::craft::stage::stone;

/// Returns a stack of `count` units of `mineral`.
fn of(mineral: Mineral, count: u16) -> SlotEntry {
    SlotEntry::Stack {
        stuff: Stuff::Mineral(mineral),
        material: mineral.material(),
        count,
    }
}

/// Returns how many units slot `at` of `pack` holds, or 0.
fn units(pack: &Pack, at: usize) -> u16 {
    pack.grid[at].map_or(0, |entry| entry.units())
}

/// An empty pack takes a pick-up into the first hotbar slot, and a second stuff into the next.
#[test]
fn a_pick_up_goes_to_the_first_hotbar_slot() {
    let mut pack = Pack::default();
    assert!((pack.stow(stone(Mineral::Flint, 2.5), 25.0) - 2.5).abs() < 1e-4);
    assert_eq!(pack.grid[0], Some(of(Mineral::Flint, 10)));
    pack.stow(stone(Mineral::Basalt, 1.0), 25.0);
    assert_eq!(pack.grid[1], Some(of(Mineral::Basalt, 4)));
    assert!(pack.grid[BAR_SLOTS..].iter().all(Option::is_none));
}

/// A pick-up tops up the stacks of its stuff, the hotbar one before the pack one, and only what is
/// left goes to the first empty hotbar slot.
#[test]
fn a_pick_up_merges_hotbar_first_then_pack() {
    let mut pack = Pack::default();
    pack.grid[3] = Some(of(Mineral::Flint, 30));
    pack.grid[BAR_SLOTS + 2] = Some(of(Mineral::Flint, 60));
    pack.sync_views();
    let flint = (Stuff::Mineral(Mineral::Flint), Mineral::Flint.material());
    assert_eq!(pack.add_stack(flint.0, flint.1, 10), 10);
    assert_eq!((units(&pack, 3), units(&pack, BAR_SLOTS + 2)), (40, 60));
    assert_eq!(pack.add_stack(flint.0, flint.1, 30), 30);
    assert_eq!((units(&pack, 3), units(&pack, BAR_SLOTS + 2)), (64, 64));
    assert_eq!(units(&pack, 0), 2);
    assert_eq!(pack.count_of(&flint.0), 130);
}

/// With every hotbar slot taken by something else, a pick-up goes to the first empty pack slot;
/// once a hotbar slot is free again, what a stack does not take goes there.
#[test]
fn a_full_hotbar_sends_the_pick_up_to_the_pack() {
    let mut pack = Pack::default();
    for slot in pack.grid.iter_mut().take(BAR_SLOTS) {
        *slot = Some(of(Mineral::Basalt, 64));
    }
    pack.grid[BAR_SLOTS] = Some(of(Mineral::Basalt, 64));
    pack.sync_views();
    let copper = (Stuff::Mineral(Mineral::Copper), Mineral::Copper.material());
    assert_eq!(pack.add_stack(copper.0, copper.1, 5), 5);
    assert_eq!(pack.grid[BAR_SLOTS + 1], Some(of(Mineral::Copper, 5)));
    pack.grid[2] = None;
    pack.sync_views();
    assert_eq!(pack.add_stack(copper.0, copper.1, 70), 70);
    assert_eq!((units(&pack, BAR_SLOTS + 1), units(&pack, 2)), (64, 11));
}
