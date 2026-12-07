//! Moves between the chest and the pack in one action: Shift-transfer of a whole slot across, and
//! the split of a stack in half within its own container.

use abstractions_net::chest::{ChestItem, ITEM_STACK};

use super::ui_ops::{put_chest_item, remove_pack_entry, set};
use super::{ChestCursor, ChestWorld, OpenChest, codec, hold};
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};

/// Returns the first empty slot of the pack other than `skip`, behind the hotbar first.
fn free_slot(pack: &Pack, skip: Option<usize>) -> Option<usize> {
    (BAR_SLOTS..pack.grid.len())
        .chain(0..BAR_SLOTS)
        .find(|&i| Some(i) != skip && pack.grid[i].is_none())
}

/// Adds the stack `item` of chest slot `idx` of chest `id` onto the stacks and free slots of the
/// pack, leaving in the chest what does not fit. Returns false when none of it fits.
fn stack_into_pack(
    world: &mut ChestWorld,
    pack: &mut Pack,
    (id, idx): (u64, usize),
    item: ChestItem,
) -> bool {
    let Some(SlotEntry::Stack {
        stuff,
        material,
        count,
    }) = codec::decode_to_pack(&item, pack)
    else {
        return false;
    };
    let added = pack.add_stack(stuff, material, count);
    if added == 0 {
        return false;
    }
    let rem = (count > added).then(|| ChestItem {
        kind: ITEM_STACK,
        count: count - added,
        data: item.data,
    });
    set(world, id, idx, rem);
    true
}

/// Moves the item in chest slot `idx` of chest `id` into the pack: a stack onto the stacks and
/// free slots of the pack, anything else into a free slot.
fn take_from_chest(world: &mut ChestWorld, pack: &mut Pack, id: u64, idx: usize) -> bool {
    let Some(item) = world
        .chests
        .find(id)
        .and_then(|p| p.slots.get(idx))
        .and_then(Option::as_ref)
        .cloned()
    else {
        return false;
    };
    if item.kind == ITEM_STACK {
        return stack_into_pack(world, pack, (id, idx), item);
    }
    let Some(free) = free_slot(pack, None) else {
        return false;
    };
    pack.grid[free] = codec::decode_to_pack(&item, pack);
    pack.sync_views();
    set(world, id, idx, None);
    true
}

/// Moves the item in pack slot `idx` into chest `id`, keeping in the pack what does not fit.
fn give_from_pack(world: &mut ChestWorld, pack: &mut Pack, id: u64, idx: usize) -> bool {
    let Some(encoded) = pack
        .grid
        .get(idx)
        .copied()
        .flatten()
        .and_then(|e| codec::encode_slot(&e, pack))
    else {
        return false;
    };
    let before = encoded.count;
    let rem = put_chest_item(world, id, encoded);
    if rem.as_ref().is_some_and(|r| r.count >= before) {
        return false;
    }
    let _ = remove_pack_entry(pack, idx);
    pack.grid[idx] = rem.as_ref().and_then(|r| codec::decode_to_pack(r, pack));
    pack.sync_views();
    true
}

/// Instantly moves the item at `from` across containers (chest <-> pack).
pub fn shift_transfer(world: &mut ChestWorld, pack: &mut Pack, id: u64, from: ChestCursor) -> bool {
    match from {
        ChestCursor::Chest(idx) => take_from_chest(world, pack, id, idx),
        ChestCursor::Pack(idx) => give_from_pack(world, pack, id, idx),
    }
}

/// Splits the stack in slot `idx` of chest `id` in half into its first other empty cargo slot.
fn split_chest(world: &mut ChestWorld, id: u64, idx: usize) -> bool {
    let Some((slots, room)) = world
        .chests
        .find(id)
        .map(|p| (p.slots.clone(), hold::room(p)))
    else {
        return false;
    };
    let Some(item) = slots
        .get(idx)
        .and_then(Option::as_ref)
        .filter(|i| i.kind == ITEM_STACK && i.count > 1)
    else {
        return false;
    };
    let Some(free) = (0..room).find(|&i| i != idx && slots.get(i) == Some(&None)) else {
        return false;
    };
    let half = item.count.div_ceil(2);
    let part = |count| ChestItem {
        kind: ITEM_STACK,
        count,
        data: item.data.clone(),
    };
    set(world, id, idx, Some(part(item.count - half)));
    set(world, id, free, Some(part(half)));
    true
}

/// Splits the stack in pack slot `idx` in half into the first other empty slot of the pack.
fn split_pack(pack: &mut Pack, idx: usize) -> bool {
    let Some(free) = free_slot(pack, Some(idx)) else {
        return false;
    };
    let Some(split) = pack.split_slot(idx) else {
        return false;
    };
    pack.grid[free] = Some(split);
    pack.sync_views();
    true
}

/// Right-click splits a stack at `target` in half into the first empty slot of the same container.
pub fn split_slot(
    world: &mut ChestWorld,
    pack: &mut Pack,
    open: &mut OpenChest,
    target: ChestCursor,
) -> bool {
    let Some(id) = open.id else { return false };
    open.selected = None;
    match target {
        ChestCursor::Chest(idx) => split_chest(world, id, idx),
        ChestCursor::Pack(idx) => split_pack(pack, idx),
    }
}
