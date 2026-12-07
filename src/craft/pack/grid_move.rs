//! Moving slots in the grid: swapping and merging two, quick-moving one between the hotbar and the
//! pack, and sorting the pack.

use std::ops::Range;

use super::slot::{BAR_SLOTS, SlotEntry};
use super::{Item, Pack};
use crate::craft::armor::Armor;
use crate::craft::gun::Gun;
use crate::craft::matter::{Material, Stuff};

/// Returns sort rank and label so pack sorting groups items predictably by kind.
fn sort_key(pack: &Pack, entry: &SlotEntry) -> (u8, String) {
    match *entry {
        SlotEntry::Tool(id) => (0, pack.item(id).map_or_else(String::new, Item::name)),
        SlotEntry::Gun(id) => (1, pack.gun(id).map_or_else(String::new, Gun::name)),
        SlotEntry::Armor(id) => (2, pack.armor(id).map_or_else(String::new, Armor::name)),
        SlotEntry::Stack { stuff, .. } => {
            let group = match stuff {
                Stuff::Placeable(_) | Stuff::Backpack(_) | Stuff::Device(_) | Stuff::Fitting(_) => {
                    3
                }
                Stuff::Bullet(_) | Stuff::Round(..) => 4,
                Stuff::Charge(_) => 5,
                Stuff::Wood(_) => 6,
                Stuff::Mineral(_) => 7,
                Stuff::Tissue { .. } | Stuff::Glowcap => 8,
            };
            (group, super::called(&stuff).to_string())
        }
    }
}

/// Tops up the partial stacks of `stuff` among `slots`, in order, from `count`, which keeps what
/// none of them took.
pub(super) fn top_up<'a>(
    slots: impl IntoIterator<Item = &'a mut SlotEntry>,
    stuff: Stuff,
    count: &mut u16,
) {
    for slot in slots {
        if *count == 0 {
            break;
        }
        if let SlotEntry::Stack {
            stuff: s,
            count: has,
            ..
        } = slot
            && *s == stuff
            && *has < stuff.stack()
        {
            let add = (*count).min(stuff.stack() - *has);
            *has += add;
            *count -= add;
        }
    }
}

/// Returns a stack of `count` items of `stuff` and `material`.
fn stack(stuff: Stuff, material: Material, count: u16) -> SlotEntry {
    SlotEntry::Stack {
        stuff,
        material,
        count,
    }
}

/// Returns the stacks of `count` items of `stuff` and `material`, each as full as a stack holds.
fn stacks(stuff: Stuff, material: Material, mut count: u16) -> Vec<SlotEntry> {
    let mut out = Vec::new();
    while count > 0 {
        let put = count.min(stuff.stack());
        out.push(stack(stuff, material, put));
        count -= put;
    }
    out
}

impl Pack {
    /// Merges the stack in slot `from` into the stack of the same stuff in slot `to`, returning
    /// false, changing nothing, when they do not merge.
    fn merge(&mut self, from: usize, to: usize) -> bool {
        let (
            Some(SlotEntry::Stack {
                stuff: a,
                count: ca,
                ..
            }),
            Some(SlotEntry::Stack {
                stuff: b,
                material: mb,
                count: cb,
            }),
        ) = (self.grid[from], self.grid[to])
        else {
            return false;
        };
        if a != b || cb >= b.stack() {
            return false;
        }
        let move_n = ca.min(b.stack() - cb);
        self.grid[to] = Some(stack(b, mb, cb + move_n));
        let left = ca - move_n;
        self.grid[from] = (left > 0).then_some(stack(a, mb, left));
        true
    }

    /// Swaps or merges slot `from` into slot `to`, returning true when anything changed.
    pub fn swap_slots(&mut self, from: usize, to: usize) -> bool {
        self.ensure_grid();
        if from >= self.capacity() || to >= self.capacity() || from == to {
            return false;
        }
        if !self.merge(from, to) {
            self.grid.swap(from, to);
        }
        self.sync_views();
        true
    }

    /// Quick-moves slot `from` between the hotbar (`0..6`) and the pack grid after it.
    pub fn quick_move(&mut self, from: usize) -> bool {
        self.ensure_grid();
        let Some(entry) = self.grid.get(from).copied().flatten() else {
            return false;
        };
        let range: Range<usize> = if from < BAR_SLOTS {
            BAR_SLOTS..self.capacity()
        } else {
            0..BAR_SLOTS
        };
        if let SlotEntry::Stack {
            stuff,
            material,
            mut count,
        } = entry
        {
            let near = &mut self.grid[range.clone()];
            top_up(near.iter_mut().flatten(), stuff, &mut count);
            self.grid[from] = (count > 0).then_some(stack(stuff, material, count));
            if count == 0 {
                self.sync_views();
                return true;
            }
        }
        let dst = range.clone().find(|&i| self.grid[i].is_none());
        if let Some(dst) = dst {
            self.grid.swap(from, dst);
        }
        self.sync_views();
        dst.is_some()
    }

    /// Merges matching stacks in the pack grid after the hotbar and sorts them by item category.
    pub fn sort_grid(&mut self) {
        self.ensure_grid();
        let raw: Vec<SlotEntry> = self.grid[BAR_SLOTS..]
            .iter_mut()
            .filter_map(Option::take)
            .collect();
        let mut merged: Vec<SlotEntry> = Vec::with_capacity(raw.len());
        for item in raw {
            match item {
                SlotEntry::Stack {
                    stuff,
                    material,
                    mut count,
                } => {
                    top_up(merged.iter_mut(), stuff, &mut count);
                    merged.extend(stacks(stuff, material, count));
                }
                other => merged.push(other),
            }
        }
        merged.sort_by_key(|a| sort_key(self, a));
        let room = self.capacity() - BAR_SLOTS;
        for (idx, item) in merged.into_iter().take(room).enumerate() {
            self.grid[BAR_SLOTS + idx] = Some(item);
        }
        self.sync_views();
    }
}
