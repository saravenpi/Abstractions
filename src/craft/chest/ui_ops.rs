//! Pure dual-grid chest and pack slot operations: swap, merge, click and quick-stack. Shift-transfer
//! and split are in [`super::ui_move`].

use abstractions_net::chest::{ChestItem, ITEM_STACK};
use abstractions_net::wire::ChestAct;

use super::ui_move::shift_transfer;
pub(super) use super::ui_move::split_slot;
use super::{ChestCursor, ChestWorld, OpenChest, codec, hold, stack, ui_drag};
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};

/// Clears `pack.grid[idx]`, pruning any unreferenced tool or firearm record from `pack`.
pub(super) fn remove_pack_entry(pack: &mut Pack, idx: usize) -> Option<SlotEntry> {
    let entry = pack.grid.get_mut(idx)?.take()?;
    match entry {
        SlotEntry::Tool(id)
            if !pack
                .grid
                .iter()
                .any(|s| matches!(s, Some(SlotEntry::Tool(h)) if *h == id)) =>
        {
            pack.items.retain(|i| i.id != id);
        }
        SlotEntry::Gun(id)
            if !pack
                .grid
                .iter()
                .any(|s| matches!(s, Some(SlotEntry::Gun(h)) if *h == id)) =>
        {
            pack.guns.retain(|g| g.id != id);
        }
        _ => {}
    }
    pack.sync_views();
    Some(entry)
}

/// Sets slot `slot` of chest `id` to `item` through [`ChestAct::SetSlot`].
pub(super) fn set(world: &mut ChestWorld, id: u64, slot: usize, item: Option<ChestItem>) {
    world.emit(ChestAct::SetSlot {
        id,
        slot: slot as u8,
        item,
    });
}

/// Deposits `item` into chest `id`, filling partial matching stacks first then an empty slot, in
/// the cargo slots of a hold only.
pub fn put_chest_item(world: &mut ChestWorld, id: u64, mut item: ChestItem) -> Option<ChestItem> {
    let Some(prop) = world.chests.find(id) else {
        return Some(item);
    };
    let mut slots = prop.slots.clone();
    slots.truncate(hold::room(prop));
    let most = stack::cap(&item);
    for (i, cell) in slots.iter().enumerate() {
        let Some(dst) = cell.as_ref().filter(|d| {
            item.kind == ITEM_STACK && d.kind == ITEM_STACK && d.data == item.data && d.count < most
        }) else {
            continue;
        };
        let add = item.count.min(most - dst.count);
        let next = ChestItem {
            kind: ITEM_STACK,
            count: dst.count + add,
            data: dst.data.clone(),
        };
        item.count -= add;
        set(world, id, i, Some(next));
        if item.count == 0 {
            return None;
        }
    }
    if let Some(empty) = slots.iter().position(Option::is_none) {
        set(world, id, empty, Some(item));
        return None;
    }
    Some(item)
}

/// Swaps or merges two slots inside chest `id` via [`ChestAct::SetSlot`].
pub(super) fn swap_chest_slots(world: &mut ChestWorld, id: u64, from: usize, to: usize) -> bool {
    let Some(slots) = world.chests.find(id).map(|p| p.slots.clone()) else {
        return false;
    };
    if from >= slots.len() || to >= slots.len() || from == to {
        return false;
    }
    let (mut src, mut dst) = (slots[from].clone(), slots[to].clone());
    if let (Some(a), Some(b)) = (src.as_mut(), dst.as_mut())
        && a.kind == ITEM_STACK
        && b.kind == ITEM_STACK
        && a.data == b.data
        && b.count < stack::cap(b)
    {
        let add = a.count.min(stack::cap(b) - b.count);
        b.count += add;
        a.count -= add;
        set(world, id, to, Some(b.clone()));
        set(world, id, from, (a.count > 0).then(|| a.clone()));
        return true;
    }
    set(world, id, from, dst);
    set(world, id, to, src);
    true
}

/// Merges the stack `ci` of chest slot `c_idx` with the stack `pi` of pack slot `p_idx`, into the
/// pack when `to_pack`. Returns false, changing nothing, when they do not stack or the target is
/// full.
fn merge_cross(
    (world, pack, id): (&mut ChestWorld, &mut Pack, u64),
    (c_idx, p_idx): (usize, usize),
    (mut ci, mut pi): (ChestItem, ChestItem),
    to_pack: bool,
) -> bool {
    if ci.kind != ITEM_STACK || pi.kind != ITEM_STACK || ci.data != pi.data {
        return false;
    }
    let (src, dst) = if to_pack {
        (&mut ci, &mut pi)
    } else {
        (&mut pi, &mut ci)
    };
    let most = stack::cap(dst);
    if dst.count >= most {
        return false;
    }
    let add = src.count.min(most - dst.count);
    dst.count += add;
    src.count -= add;
    set(world, id, c_idx, (ci.count > 0).then_some(ci));
    pack.grid[p_idx] = (pi.count > 0)
        .then(|| codec::decode_to_pack(&pi, pack))
        .flatten();
    pack.sync_views();
    true
}

/// Swaps or merges between chest slot `c_idx` and pack slot `p_idx`.
pub(super) fn swap_cross(
    world: &mut ChestWorld,
    pack: &mut Pack,
    id: u64,
    (c_idx, p_idx): (usize, usize),
    to_pack: bool,
) -> bool {
    let Some(c_item) = world
        .chests
        .find(id)
        .and_then(|p| p.slots.get(c_idx))
        .cloned()
    else {
        return false;
    };
    if p_idx >= pack.grid.len() {
        return false;
    }
    let p_item = pack.grid[p_idx].and_then(|e| codec::encode_slot(&e, pack));
    if let (Some(ci), Some(pi)) = (c_item.clone(), p_item.clone())
        && merge_cross((world, pack, id), (c_idx, p_idx), (ci, pi), to_pack)
    {
        return true;
    }
    let _ = remove_pack_entry(pack, p_idx);
    pack.grid[p_idx] = c_item
        .as_ref()
        .and_then(|item| codec::decode_to_pack(item, pack));
    pack.sync_views();
    set(world, id, c_idx, p_item);
    true
}

/// Handles left-clicking `target`: Shift transfers immediately; otherwise selects or swaps/merges.
pub fn click_slot(
    world: &mut ChestWorld,
    pack: &mut Pack,
    open: &mut OpenChest,
    target: ChestCursor,
    shift: bool,
) -> bool {
    let Some(id) = open.id else {
        return false;
    };
    if shift {
        open.selected = None;
        return shift_transfer(world, pack, id, target);
    }
    if let Some(from) = open.selected.take() {
        return ui_drag::move_slot(world, pack, id, (from, target));
    }
    let has = match target {
        ChestCursor::Chest(i) => world
            .chests
            .find(id)
            .and_then(|p| p.slots.get(i))
            .is_some_and(Option::is_some),
        ChestCursor::Pack(i) => pack.grid.get(i).is_some_and(Option::is_some),
    };
    open.selected = has.then_some(target);
    false
}

/// Deposits matching stackable items from the pack grid, behind the hotbar, into chest `id`.
pub fn quick_stack_all(world: &mut ChestWorld, pack: &mut Pack, id: u64) -> bool {
    let Some(existing) = world.chests.find(id).map(|p| p.slots.clone()) else {
        return false;
    };
    let mut changed = false;
    for idx in BAR_SLOTS..pack.grid.len() {
        let Some(entry @ SlotEntry::Stack { .. }) = pack.grid[idx] else {
            continue;
        };
        let Some(encoded) = codec::encode_slot(&entry, pack) else {
            continue;
        };
        let matches = existing
            .iter()
            .flatten()
            .any(|c| c.kind == ITEM_STACK && c.data == encoded.data);
        if matches && shift_transfer(world, pack, id, ChestCursor::Pack(idx)) {
            changed = true;
        }
    }
    changed
}
