//! Stowing a heap in the cargo of a hold: the collector of a ship draws loose heaps in, and each
//! goes into the cargo slots the hold has open, onto the stacks of its stuff first, then into empty
//! slots, each slot up to the stack of its stuff. What finds no room stays out.
//!
//! The server reads no item, so the game fills the slots itself and sends each one that changed,
//! as the sort of a chest does.

use abstractions_net::chest::{ChestItem, ITEM_STACK};
use abstractions_net::wire::ChestAct;

use super::{ChestWorld, codec, hold};
use crate::craft::pack::Stack;

/// Returns the whole units of its stuff `stack` holds.
fn units(stack: &Stack) -> u32 {
    (stack.mass / stack.stuff.unit_mass()).round().max(0.0) as u32
}

/// Puts up to `units` units of the stuff of bytes `data` into `slots`, each up to `cap`: onto the
/// stacks of that stuff first, then into empty slots. Returns the units left over.
pub fn fill(slots: &mut [Option<ChestItem>], (data, cap): (&[u8], u16), mut units: u32) -> u32 {
    let same = |item: &ChestItem| item.kind == ITEM_STACK && item.data == data;
    for item in slots.iter_mut().flatten().filter(|item| same(item)) {
        let add = units.min(u32::from(cap.saturating_sub(item.count)));
        item.count += add as u16;
        units -= add;
    }
    for slot in slots.iter_mut().filter(|slot| slot.is_none()) {
        if units == 0 {
            break;
        }
        let count = units.min(u32::from(cap)) as u16;
        *slot = Some(ChestItem {
            kind: ITEM_STACK,
            count,
            data: data.to_vec(),
        });
        units -= u32::from(count);
    }
    units
}

/// Returns the open cargo slots of the hold `id` with `stack` stowed in them, and the units of it
/// left over; nothing when there is no such hold or the stack has no bytes.
fn stowed(world: &ChestWorld, id: u64, stack: &Stack) -> Option<(Vec<Option<ChestItem>>, u32)> {
    let prop = world.chests.find(id)?;
    let data = codec::stack_data(stack.stuff, stack.material)?;
    let mut slots = prop.slots[..hold::room(prop).min(prop.slots.len())].to_vec();
    let left = fill(&mut slots, (&data, stack.stuff.stack()), units(stack));
    Some((slots, left))
}

/// Returns how many kilograms of `stack` the cargo of the hold `id` has room for.
pub fn takes(world: &ChestWorld, id: u64, stack: &Stack) -> f32 {
    stowed(world, id, stack).map_or(0.0, |(_, left)| {
        (units(stack) - left) as f32 * stack.stuff.unit_mass()
    })
}

/// Stows `stack` in the cargo of the hold `id` and sends every slot that changed. Returns the
/// kilograms that found no room.
pub fn stow(world: &mut ChestWorld, id: u64, stack: &Stack) -> f32 {
    let Some((slots, left)) = stowed(world, id, stack) else {
        return stack.mass;
    };
    let before = world.chests.find(id).map(|prop| prop.slots.clone());
    let changed = slots
        .into_iter()
        .enumerate()
        .filter(|(at, item)| before.as_ref().and_then(|was| was.get(*at)) != Some(item));
    for (slot, item) in changed {
        let slot = slot as u8;
        world.emit(ChestAct::SetSlot { id, slot, item });
    }
    left as f32 * stack.stuff.unit_mass()
}
