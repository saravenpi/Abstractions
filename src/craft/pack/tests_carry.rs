//! Tests of carrying part of one slot onto another: a put down on an empty slot, a merge up to
//! the stack limit, a swap of whole slots, and nothing lost when the two slots do not take each
//! other.

use super::*;
use crate::craft::matter::{Mineral, WoodKind};
use crate::craft::stage::in_grid;

/// Returns a pack with 40 planks in its first grid slot and 10 logs in its second.
fn wood() -> Pack {
    let mut pack = Pack::default();
    pack.add_stack(Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material(), 40);
    pack.add_stack(Stuff::Wood(WoodKind::Log), WoodKind::Log.material(), 10);
    in_grid(&mut pack);
    pack
}

/// Returns how many units slot `at` of `pack` holds, or 0.
fn units(pack: &Pack, at: usize) -> u16 {
    pack.grid[at].map_or(0, |entry| entry.units())
}

/// Returns how many units of everything the pack holds, over every slot.
fn total(pack: &Pack) -> u32 {
    pack.grid
        .iter()
        .flatten()
        .map(|e| u32::from(e.units()))
        .sum()
}

/// The whole stack onto an empty slot moves there and leaves its slot empty; a part leaves the
/// rest behind.
#[test]
fn a_stack_is_put_down_on_an_empty_slot() {
    let (from, free) = (BAR_SLOTS, BAR_SLOTS + 5);
    let mut pack = wood();
    assert_eq!(pack.carry(from, free, 40), Carried::Moved(40));
    assert_eq!((units(&pack, from), units(&pack, free)), (0, 40));
    let mut pack = wood();
    assert_eq!(pack.carry(from, free, 15), Carried::Moved(15));
    assert_eq!((units(&pack, from), units(&pack, free)), (25, 15));
    assert_eq!(total(&pack), 50);
}

/// A stack carried onto one of the same stuff merges up to the stack limit and keeps the rest.
#[test]
fn a_stack_merges_up_to_its_limit() {
    let mut pack = wood();
    let (from, to) = (BAR_SLOTS, BAR_SLOTS + 5);
    pack.carry(from, to, 30);
    assert_eq!(pack.carry(from, to, 10), Carried::Moved(10));
    assert_eq!((units(&pack, from), units(&pack, to)), (0, 40));
    pack.add_stack(Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material(), 40);
    let other = (0..pack.capacity()).find(|&at| at != to && units(&pack, at) == 16);
    let other = other.expect("the planks that did not fit a stack");
    assert_eq!(units(&pack, to), STACK_MAX);
    assert_eq!(pack.carry(other, to, 16), Carried::Nothing);
    let mut pack = wood();
    pack.carry(BAR_SLOTS, BAR_SLOTS + 5, 20);
    pack.add_stack(Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material(), 30);
    let full = units(&pack, BAR_SLOTS);
    assert_eq!(full, 50);
    assert_eq!(pack.carry(BAR_SLOTS + 5, BAR_SLOTS, 20), Carried::Moved(14));
    assert_eq!(units(&pack, BAR_SLOTS + 5), 6);
}

/// A whole slot carried onto something else swaps the two; a part of a stack onto something
/// else moves nothing.
#[test]
fn whole_slots_swap_and_parts_do_not() {
    let mut pack = wood();
    let (planks, logs) = (pack.grid[BAR_SLOTS], pack.grid[BAR_SLOTS + 1]);
    assert_eq!(pack.carry(BAR_SLOTS, BAR_SLOTS + 1, 40), Carried::Swapped);
    assert_eq!(
        (pack.grid[BAR_SLOTS], pack.grid[BAR_SLOTS + 1]),
        (logs, planks)
    );
    let mut pack = wood();
    assert_eq!(pack.carry(BAR_SLOTS, BAR_SLOTS + 1, 20), Carried::Nothing);
    assert_eq!(
        (pack.grid[BAR_SLOTS], pack.grid[BAR_SLOTS + 1]),
        (planks, logs)
    );
}

/// A tool does not split: any count carries the whole of it.
#[test]
fn a_tool_moves_whole() {
    let mut pack = Pack::default();
    let id = pack.add_armor(crate::craft::armor::ArmorSlot::Head, Mineral::Flint, false);
    let at = pack
        .grid
        .iter()
        .position(|slot| *slot == id.map(SlotEntry::Armor));
    let at = at.expect("armor in the pack");
    assert_eq!(pack.carry(at, BAR_SLOTS + 9, 1), Carried::Moved(1));
    assert_eq!(pack.grid[BAR_SLOTS + 9], id.map(SlotEntry::Armor));
    assert!(pack.grid[at].is_none());
}

/// A carry onto itself, from an empty slot or out of the pack changes nothing.
#[test]
fn a_carry_that_cannot_be_changes_nothing() {
    let mut pack = wood();
    let before = pack.clone();
    assert_eq!(pack.carry(BAR_SLOTS, BAR_SLOTS, 40), Carried::Nothing);
    assert_eq!(pack.carry(BAR_SLOTS + 9, BAR_SLOTS, 1), Carried::Nothing);
    assert_eq!(pack.carry(BAR_SLOTS, pack.capacity(), 40), Carried::Nothing);
    assert_eq!(pack, before);
}
