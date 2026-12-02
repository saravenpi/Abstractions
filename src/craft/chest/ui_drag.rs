//! What a drop does on the chest screen: an item dragged from a slot to another, in the chest, in
//! the pack or from one to the other, moves as two clicks would, and the right button carries
//! half a stack to an empty slot.

use abstractions_net::chest::{ChestItem, ITEM_STACK};
use abstractions_net::wire::ChestAct;

use super::{ChestCursor, ChestWorld, OpenChest, codec, ui_ops};
use crate::craft::pack::Pack;

/// Moves the item at `from` onto `to` in chest `id`: stacks of one kind merge, anything else
/// swaps, inside a container or across the chest and the pack. A click and a drop both end here.
pub fn move_slot(
    world: &mut ChestWorld,
    pack: &mut Pack,
    id: u64,
    (from, to): (ChestCursor, ChestCursor),
) -> bool {
    match (from, to) {
        (a, b) if a == b => false,
        (ChestCursor::Chest(a), ChestCursor::Chest(b)) => ui_ops::swap_chest_slots(world, id, a, b),
        (ChestCursor::Pack(a), ChestCursor::Pack(b)) => pack.swap_slots(a, b),
        (ChestCursor::Chest(c), ChestCursor::Pack(p)) => {
            ui_ops::swap_cross(world, pack, id, (c, p), true)
        }
        (ChestCursor::Pack(p), ChestCursor::Chest(c)) => {
            ui_ops::swap_cross(world, pack, id, (c, p), false)
        }
    }
}

/// The chest and the pack a drop moves items between.
struct Stores<'a> {
    /// Every placed chest.
    world: &'a mut ChestWorld,
    /// The pack.
    pack: &'a mut Pack,
    /// The id of the open chest.
    id: u64,
}

impl Stores<'_> {
    /// Returns the item in the slot `at`, as a chest holds it, or nothing for an empty slot.
    fn item(&self, at: ChestCursor) -> Option<ChestItem> {
        match at {
            ChestCursor::Chest(slot) => self.world.chests.find(self.id)?.slots.get(slot)?.clone(),
            ChestCursor::Pack(slot) => {
                codec::encode_slot(self.pack.grid.get(slot)?.as_ref()?, self.pack)
            }
        }
    }

    /// Returns whether the slot `at` exists and holds nothing.
    fn free(&self, at: ChestCursor) -> bool {
        match at {
            ChestCursor::Chest(slot) => {
                let prop = self.world.chests.find(self.id);
                prop.and_then(|prop| prop.slots.get(slot))
                    .is_some_and(Option::is_none)
            }
            ChestCursor::Pack(slot) => self.pack.grid.get(slot).is_some_and(Option::is_none),
        }
    }

    /// Puts `item` in the slot `at`, over what is there.
    fn put(&mut self, at: ChestCursor, item: ChestItem) {
        match at {
            ChestCursor::Chest(slot) => self.world.emit(ChestAct::SetSlot {
                id: self.id,
                slot: slot as u8,
                item: Some(item),
            }),
            ChestCursor::Pack(slot) => {
                self.pack.grid[slot] = codec::decode_to_pack(&item, self.pack);
                self.pack.sync_views();
            }
        }
    }

    /// Puts half of the stack at `from` into the empty slot `to`. A single item, or one that does
    /// not stack, moves whole as a plain drop does.
    fn halve(&mut self, from: ChestCursor, to: ChestCursor) -> bool {
        let Some(stack) = self.item(from) else {
            return false;
        };
        if stack.kind != ITEM_STACK || stack.count < 2 {
            return move_slot(self.world, self.pack, self.id, (from, to));
        }
        if !self.free(to) {
            return false;
        }
        let half = stack.count.div_ceil(2);
        let (taken, left) = (
            ChestItem {
                count: half,
                ..stack.clone()
            },
            ChestItem {
                count: stack.count - half,
                ..stack
            },
        );
        self.put(to, taken);
        self.put(from, left);
        true
    }
}

/// Drops what was dragged from `from` onto `to` in the open chest, half of a stack when `half`.
/// An empty slot carries nothing. Returns whether anything moved.
pub fn drop_slot(
    world: &mut ChestWorld,
    pack: &mut Pack,
    open: &mut OpenChest,
    (from, to): (ChestCursor, ChestCursor),
    half: bool,
) -> bool {
    let Some(id) = open.id else {
        return false;
    };
    open.selected = None;
    let mut stores = Stores { world, pack, id };
    if from == to || stores.item(from).is_none() {
        return false;
    }
    match half {
        true => stores.halve(from, to),
        false => move_slot(stores.world, stores.pack, id, (from, to)),
    }
}
