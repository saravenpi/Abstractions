//! How many of a stuff one chest slot holds, and the sort of a chest that keeps to it.
//!
//! A chest slot holds as many of a stuff as a pack slot does: [`Stuff::stack`], fewer than
//! [`STACK_MAX`] for special rounds. The server reads no item, so the game sorts a chest itself
//! and sends the slots that changed.

use abstractions_net::chest::{CHEST_ITEM_BYTES, ChestItem, ITEM_STACK, STACK_MAX, sorted};
use abstractions_net::wire::{ChestAct, decode};

use super::{ChestWorld, hold};
use crate::craft::matter::{Material, Stuff};

/// Returns how many units the stack `item` may hold in one slot: [`Stuff::stack`] of its stuff,
/// or [`STACK_MAX`] when it is not a stack or its bytes do not read.
pub fn cap(item: &ChestItem) -> u16 {
    if item.kind != ITEM_STACK {
        return STACK_MAX;
    }
    let read = decode::<(Stuff, Material)>(&item.data, CHEST_ITEM_BYTES);
    read.ok()
        .flatten()
        .map_or(STACK_MAX, |((stuff, _), _)| stuff.stack())
}

/// Merges and sorts chest `id`, each stack up to its [`cap`], and sets every slot that changed.
/// A hold sorts its cargo and leaves its mounts. Returns false when there is no such chest.
pub fn sort(world: &mut ChestWorld, id: u64) -> bool {
    let Some(mut slots) = world.chests.find(id).map(|prop| prop.slots.clone()) else {
        return false;
    };
    slots.truncate(world.chests.find(id).map_or(0, hold::room));
    let next = sorted(&slots, cap);
    for (slot, (was, item)) in slots.iter().zip(next).enumerate() {
        if *was != item {
            world.emit(ChestAct::SetSlot {
                id,
                slot: slot as u8,
                item,
            });
        }
    }
    true
}
