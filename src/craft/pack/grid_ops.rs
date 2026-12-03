//! Slot grid operations: adding, draining, keeping a gun and splitting slots. Swapping,
//! quick-moving and sorting are in `grid_move`.

use super::Pack;
use super::grid_move::top_up;
use super::slot::{BAR_SLOTS, SlotEntry};
use crate::craft::gun::{Gun, GunKind};
use crate::craft::matter::{Material, Mineral, Stuff};

impl Pack {
    /// Returns the total discrete item count of `stuff` across every slot.
    pub fn count_of(&self, stuff: &Stuff) -> u32 {
        self.grid
            .iter()
            .flatten()
            .filter_map(|e| match *e {
                SlotEntry::Stack {
                    stuff: s, count, ..
                } if s == *stuff => Some(u32::from(count)),
                _ => None,
            })
            .sum()
    }

    /// Returns how many additional items of `stuff` fit into partial or empty slots.
    pub fn room_for(&self, stuff: &Stuff) -> u32 {
        self.grid
            .iter()
            .map(|slot| match *slot {
                None => u32::from(stuff.stack()),
                Some(SlotEntry::Stack {
                    stuff: s, count, ..
                }) if s == *stuff => u32::from(stuff.stack().saturating_sub(count)),
                _ => 0,
            })
            .sum()
    }

    /// Adds up to `count` items of `(stuff, material)` as a pick-up does, and returns how many fit:
    /// first onto the partial stacks of the same stuff, hotbar first, then into the first empty
    /// hotbar slot, then the first empty pack slot.
    pub fn add_stack(&mut self, stuff: Stuff, material: Material, mut count: u16) -> u16 {
        self.ensure_grid();
        let wanted = count;
        top_up(self.grid.iter_mut().flatten(), stuff, &mut count);
        for idx in 0..self.grid.len() {
            if count == 0 {
                break;
            }
            if self.grid[idx].is_none() {
                let put = count.min(stuff.stack());
                self.grid[idx] = Some(SlotEntry::Stack {
                    stuff,
                    material,
                    count: put,
                });
                count -= put;
            }
        }
        self.sync_views();
        wanted - count
    }

    /// Removes exactly `want` items of `stuff` from pack grid first then hotbar, returning false if short.
    pub fn take_count(&mut self, stuff: &Stuff, mut want: u16) -> bool {
        self.ensure_grid();
        if self.count_of(stuff) < u32::from(want) {
            return false;
        }
        for idx in self.stowing() {
            if want == 0 {
                break;
            }
            if let Some(SlotEntry::Stack {
                stuff: s, count, ..
            }) = &mut self.grid[idx]
                && *s == *stuff
            {
                let take = want.min(*count);
                *count -= take;
                want -= take;
                if *count == 0 {
                    self.grid[idx] = None;
                }
            }
        }
        self.sync_views();
        true
    }

    /// Keeps a newly crafted firearm in the first free hotbar or pack slot and returns its id.
    pub fn keep_gun(&mut self, kind: GunKind, barrel: Mineral) -> Option<u32> {
        self.ensure_grid();
        let slot = self.grid.iter().position(Option::is_none)?;
        let id = self.next;
        self.next = self.next.wrapping_add(1);
        self.guns.push(Gun::new(id, kind, barrel));
        self.grid[slot] = Some(SlotEntry::Gun(id));
        self.sync_views();
        Some(id)
    }

    /// Takes half (rounded up) of slot `at` into a detached `SlotEntry`.
    pub fn split_slot(&mut self, at: usize) -> Option<SlotEntry> {
        self.ensure_grid();
        let entry = self.grid.get(at).copied().flatten()?;
        match entry {
            SlotEntry::Stack {
                stuff,
                material,
                count,
            } if count > 1 => {
                let half = count.div_ceil(2);
                self.grid[at] = Some(SlotEntry::Stack {
                    stuff,
                    material,
                    count: count - half,
                });
                self.sync_views();
                Some(SlotEntry::Stack {
                    stuff,
                    material,
                    count: half,
                })
            }
            other => {
                self.grid[at] = None;
                self.sync_views();
                Some(other)
            }
        }
    }

    /// Puts tool `id` into hotbar slot `slot`, keeping `grid` and `bar.slots` synchronized.
    pub fn put_bar(&mut self, slot: usize, id: u32) {
        self.ensure_grid();
        if slot >= BAR_SLOTS {
            return;
        }
        self.bar.put(slot, id);
        self.sync_bar_into_grid();
        self.sync_views();
    }
}
