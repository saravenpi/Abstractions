//! Taking worn armor off, sorting the pack, putting a chosen slot down on the ground, and the
//! deeds of the recipe catalog, kept apart so `deeds.rs` stays compact. A fitting of the ship is
//! built at the workshop of the base straight into the hold of the ship landed there, from the ore
//! that hold carries.

use bevy::prelude::*;

use super::catalog_panel::chosen;
use super::catalog_ui::filtered_recipes;
use super::deeds::Deed;
use super::paint::cargo_of;
use crate::craft::armor::ArmorSlot;
use crate::craft::build::book::make;
use crate::craft::build::catalog::{Blueprint, BlueprintOutput, Category};
use crate::craft::build::catalog_craft::max_craftable;
use crate::craft::build::station::Station;
use crate::craft::chest::fit_in::{self, AWAY, WORKSHOP};
use crate::craft::chest::stock;
use crate::craft::fit::Fitting;
use crate::craft::ground::{shed_one, shed_slot};
use crate::craft::matter::{Mineral, Stuff};

/// Where the fittings a recipe makes go: the hold, the fitting and its slots, or nothing for a
/// recipe that makes none.
type Fit = Option<(u64, Fitting, Vec<usize>)>;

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

    /// Puts one of the chosen slot down on the ground, or the whole of it when `whole`, and returns
    /// whether there was something to put down.
    pub(super) fn drop_grid_or_row(&mut self, whole: bool) -> bool {
        let Some(idx) = self.bench.selected_slot else {
            return false;
        };
        if self.pack.grid.get(idx).is_none_or(Option::is_none) {
            return false;
        }
        match whole {
            true => shed_slot(&mut self.pack, &mut self.shed, idx),
            false => shed_one(&mut self.pack, &mut self.shed, idx),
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
        let cargo = cargo_of(self.holds.as_deref(), self.chests.as_deref(), &self.pack);
        let stock = [&*self.pack, &cargo][usize::from(stock::fitting(bp))];
        let n = if times == 0 {
            max_craftable(bp, stock, self.bench.bullet_mineral).max(1)
        } else {
            times
        };
        self.bench.note = match self.fit_slots(bp, n) {
            Ok(fit) => self.make_into(bp, n, fit),
            Err(err) => err.to_string(),
        };
        let mineral = self.bench.bullet_mineral;
        let recipes = filtered_recipes(listing, self.bench.category, &self.pack, mineral);
        let kept = recipes.iter().position(|other| other.id == bp.id);
        self.bench.recipe_idx = kept.unwrap_or(self.bench.recipe_idx);
    }

    /// Returns where the `n` fittings `bp` makes go: the hold standing at the base and its free
    /// slots, or why they cannot be built here. Nothing for a recipe that makes no fitting.
    fn fit_slots(&self, bp: &Blueprint, n: u16) -> Result<Fit, &'static str> {
        let BlueprintOutput::Stack {
            stuff: Stuff::Fitting(fitting),
            count,
        } = bp.output
        else {
            return Ok(None);
        };
        if self.here.station() != Some(Station::Workshop) {
            return Err(WORKSHOP);
        }
        let docked = self.holds.as_deref().and_then(|holds| holds.docked);
        let (Some(id), Some(world)) = (docked, self.chests.as_deref()) else {
            return Err(AWAY);
        };
        let slots = fit_in::room_for(world, id, fitting, count.saturating_mul(n))?;
        Ok(Some((id, fitting, slots)))
    }

    /// Makes `n` batches of `bp` from the pack, or a fitting from the ore of its hold into the
    /// slots `fit` of that hold, and returns what the screen says: what the hold lacks, if it does.
    fn make_into(&mut self, bp: &Blueprint, n: u16, fit: Fit) -> String {
        let (Some((id, fitting, slots)), Some(world)) = (fit, self.chests.as_deref_mut()) else {
            let made = make(bp, &mut self.pack, self.bench.bullet_mineral, n);
            return made.unwrap_or_else(str::to_string);
        };
        let cargo = stock::cargo(world, id).unwrap_or_default();
        if let Some(words) = stock::lacking(&cargo, bp, n) {
            return words;
        }
        stock::draw(world, id, bp, n);
        fit_in::fit(world, id, fitting, &slots);
        match self.pack.book.made_now(bp.id) {
            true => format!("First {}. {}", bp.name, bp.summary),
            false => format!("Built {n} {}.", bp.name),
        }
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
