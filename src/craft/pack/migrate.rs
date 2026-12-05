//! Moving a pack of an older save into the slot grid: its tools, guns and mass heaps.

use super::slot::{MAX_SLOTS, STACK_MAX, SlotEntry};
use super::tune::CRUMB;
use super::{Pack, Stack};
use crate::craft::matter::Stuff;

/// Converts a legacy mass heap into discrete units (`>= 1`).
pub(super) fn units_from_mass(stuff: &Stuff, mass: f32) -> u16 {
    let unit = stuff.unit_mass().max(1e-4);
    (mass / unit).round().max(1.0).min(f32::from(u16::MAX)) as u16
}

impl Pack {
    /// Gives the grid the rows of the worn backpack, and migrates legacy `items` and `stacks` TOML
    /// data into `grid[0..30]` when `grid` is empty.
    pub fn ensure_grid(&mut self) {
        self.grow();
        let empty = self.grid.iter().all(Option::is_none);
        if !empty || (self.items.is_empty() && self.guns.is_empty() && self.stacks.is_empty()) {
            return;
        }
        self.migrate_tools_and_guns();
        self.migrate_legacy_stacks();
        self.sync_views();
    }

    /// Names every tool that no slot names in a free slot, on a grid grown to [`MAX_SLOTS`]: a
    /// tool kept by a full pack, as a cache left before 0.18 holds them, is carried and shown
    /// nowhere. A tool that still finds no slot stays as it was.
    pub(super) fn seat(&mut self) {
        let named = |grid: &[Option<SlotEntry>], id: u32| {
            let names =
                |slot: &Option<SlotEntry>| matches!(slot, Some(SlotEntry::Tool(has)) if *has == id);
            grid.iter().any(names)
        };
        let ids = self.items.iter().map(|item| item.id);
        let loose: Vec<u32> = ids.filter(|id| !named(&self.grid, *id)).collect();
        if loose.is_empty() {
            return;
        }
        self.grid.resize(self.grid.len().max(MAX_SLOTS), None);
        for id in loose {
            if let Some(slot) = self.grid.iter_mut().find(|slot| slot.is_none()) {
                *slot = Some(SlotEntry::Tool(id));
            }
        }
    }

    /// Moves existing `items` and `guns` into `grid`, honoring existing hotbar slot bindings.
    fn migrate_tools_and_guns(&mut self) {
        for (i, id) in self.bar.slots.into_iter().enumerate() {
            if let Some(id) = id.filter(|id| self.items.iter().any(|it| it.id == *id)) {
                self.grid[i] = Some(SlotEntry::Tool(id));
            }
        }
        let item_ids: Vec<u32> = self.items.iter().map(|i| i.id).collect();
        for id in item_ids {
            let bound = self
                .grid
                .iter()
                .any(|s| matches!(s, Some(SlotEntry::Tool(has)) if *has == id));
            if !bound && let Some(slot) = self.grid.iter_mut().find(|s| s.is_none()) {
                *slot = Some(SlotEntry::Tool(id));
            }
        }
        let gun_ids: Vec<u32> = self.guns.iter().map(|g| g.id).collect();
        for id in gun_ids {
            if let Some(slot) = self.grid.iter_mut().find(|s| s.is_none()) {
                *slot = Some(SlotEntry::Gun(id));
            }
        }
    }

    /// Splits legacy continuous-kg `stacks` across discrete 64-item grid slots.
    fn migrate_legacy_stacks(&mut self) {
        let legacy = std::mem::take(&mut self.stacks);
        for stack in legacy {
            if stack.mass < CRUMB {
                continue;
            }
            self.spread(&stack, units_from_mass(&stack.stuff, stack.mass));
        }
    }

    /// Lays `left` units of the legacy `stack` into the empty slots in stowing order, a full stack
    /// each.
    fn spread(&mut self, stack: &Stack, mut left: u16) {
        for idx in self.stowing() {
            if left == 0 {
                break;
            }
            if self.grid[idx].is_none() {
                let put = left.min(STACK_MAX);
                self.grid[idx] = Some(SlotEntry::Stack {
                    stuff: stack.stuff,
                    material: stack.material,
                    count: put,
                });
                left -= put;
            }
        }
    }
}
