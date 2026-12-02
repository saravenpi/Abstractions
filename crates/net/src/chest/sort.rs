//! Sorting a chest: matching stacks merged up to how many one slot holds, then every item in
//! `(kind, data, count desc)` order.

use super::slots::{chest_slots_mut, merge_into};
use super::{ChestItem, Chests, ITEM_STACK, STACK_MAX};

/// Merges `item` into the `merged` stacks up to `most` units each, and appends what is left as
/// one item, so merging never makes more items than it was given.
fn merge_item(merged: &mut Vec<ChestItem>, mut item: ChestItem, most: u16) {
    if item.kind == ITEM_STACK {
        for dst in merged.iter_mut() {
            merge_into(dst, &mut item, most);
        }
    }
    if item.count > 0 {
        merged.push(item);
    }
}

/// Returns `slots` with matching stacks merged, each up to the count `cap` gives for it (at most
/// [`STACK_MAX`]), and every item sorted by `(kind, data, count desc)`, the empty slots last. The
/// game knows how many of a stuff one slot holds: the server, which reads no item, merges up to
/// [`STACK_MAX`].
pub fn sorted(
    slots: &[Option<ChestItem>],
    cap: impl Fn(&ChestItem) -> u16,
) -> Vec<Option<ChestItem>> {
    let mut merged = Vec::with_capacity(slots.len());
    for item in slots.iter().flatten() {
        let most = cap(item).clamp(1, STACK_MAX);
        merge_item(&mut merged, item.clone(), most);
    }
    merged.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then_with(|| a.data.cmp(&b.data))
            .then_with(|| b.count.cmp(&a.count))
    });
    let mut out: Vec<Option<ChestItem>> = merged.into_iter().map(Some).collect();
    out.resize(slots.len(), None);
    out
}

impl Chests {
    /// Compacts matching stacks up to the count `cap` gives for each and sorts all items in chest
    /// `id` by `(kind, data, count desc)`.
    pub fn sort_slots(&mut self, id: u64, cap: impl Fn(&ChestItem) -> u16) -> bool {
        let Some(slots) = chest_slots_mut(self, id) else {
            return false;
        };
        *slots = sorted(slots, cap);
        true
    }
}
