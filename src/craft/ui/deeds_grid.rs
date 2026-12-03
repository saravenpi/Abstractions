//! Taking worn armor off, sorting the pack, putting a chosen slot down on the ground, and the
//! deeds of the recipe catalog, kept apart so `deeds.rs` stays compact.

use bevy::prelude::*;

use super::catalog_panel::chosen;
use super::catalog_ui::filtered_recipes;
use super::deeds::Deed;
use crate::craft::armor::ArmorSlot;
use crate::craft::build::book::make;
use crate::craft::build::catalog::Category;
use crate::craft::build::catalog_craft::max_craftable;
use crate::craft::ground::{Thing, shed_slot};
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::SlotEntry;

impl Deed<'_> {
    /// Takes the armor worn in `slot` off into the first free slot of the pack, or says why it
    /// stays on.
    pub fn unequip(&mut self, slot: ArmorSlot) {
        let title = self.pack.equipped_armor(slot).map(|a| a.name());
        if self.pack.unequip_armor(slot) {
            self.bench.note = format!("Unequipped {}.", title.unwrap_or_default());
        } else if title.is_some() {
            self.bench.note = "Pack full: free a slot to unequip armour.".to_string();
        }
    }

    /// Sorts and compacts all stacks inside the pack grid.
    pub fn sort_pack(&mut self) {
        self.pack.sort_grid();
        self.bench.held = None;
        self.bench.note = "Sorted pack slots.".to_string();
    }

    /// Drops the currently selected grid slot (or falls back to row cursor).
    pub(super) fn drop_grid_or_row(&mut self, half: bool) -> bool {
        let Some(idx) = self.bench.selected_slot else {
            return false;
        };
        if self.pack.grid.get(idx).is_none_or(Option::is_none) {
            return false;
        }
        if half {
            if let Some(split) = self.pack.split_slot(idx) {
                if let SlotEntry::Stack {
                    stuff,
                    material,
                    count,
                } = split
                {
                    let mass = f32::from(count) * stuff.unit_mass();
                    self.shed.0.push(Thing::Heap(crate::craft::pack::Stack {
                        stuff,
                        material,
                        mass,
                    }));
                } else {
                    self.pack.grid[idx] = Some(split);
                    self.pack.sync_views();
                }
            }
        } else {
            shed_slot(&mut self.pack, &mut self.shed, idx);
        }
        self.bench.held = None;
        true
    }

    /// Crafts `times` batches (`0` means Craft Max) of the focused catalog recipe.
    pub fn craft_batch(&mut self, times: u16) {
        let listing = self.bench.listing(self.here.station());
        let Some(bp) = chosen(&self.pack, &self.bench, self.here.station()) else {
            self.bench.note = "No recipe selected.".to_string();
            return;
        };
        let n = if times == 0 {
            max_craftable(bp, &self.pack, self.bench.bullet_mineral).max(1)
        } else {
            times
        };
        self.bench.note = match make(bp, &mut self.pack, self.bench.bullet_mineral, n) {
            Ok(msg) => msg,
            Err(err) => err.to_string(),
        };
        let mineral = self.bench.bullet_mineral;
        let recipes = filtered_recipes(listing, self.bench.category, &self.pack, mineral);
        let kept = recipes.iter().position(|other| other.id == bp.id);
        self.bench.recipe_idx = kept.unwrap_or(self.bench.recipe_idx);
    }

    /// Cycles [`Bench::bullet_mineral`] through carried minerals first, falling back to [`Mineral::ALL`].
    pub fn cycle_mineral(&mut self) {
        let carried: Vec<Mineral> = Mineral::ALL
            .into_iter()
            .filter(|m| self.pack.count_of(&Stuff::Mineral(*m)) > 0)
            .collect();
        let pool = if carried.is_empty() {
            Mineral::ALL.as_slice()
        } else {
            carried.as_slice()
        };
        let pos = pool
            .iter()
            .position(|m| *m == self.bench.bullet_mineral)
            .map_or(0, |p| (p + 1) % pool.len());
        self.bench.bullet_mineral = pool[pos];
        let name = crate::craft::pack::called(&Stuff::Mineral(self.bench.bullet_mineral));
        self.bench.note = format!("Ore: {name}.");
    }

    /// Handles category tab switching inside the Workshop.
    pub fn pick_category(&mut self, cat: Category) {
        self.bench.category = cat;
        self.bench.recipe_idx = 0;
        self.bench.note.clear();
    }
}
