//! The pack: a 24-slot grid, 6 hotbar slots (stacks up to 64), backpack rows, tools and firearms.

mod bag;
mod bar;
mod carry;
mod find;
mod grid_move;
mod grid_ops;
mod item;
mod kept;
mod kit;
mod lend;
mod load;
mod make;
mod migrate;
mod notice;
mod pick;
mod save;
mod slot;
mod slots;
pub mod tune;
mod words;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_bag;
#[cfg(test)]
mod tests_carry;
#[cfg(test)]
mod tests_depth;
#[cfg(test)]
mod tests_hold;
#[cfg(test)]
mod tests_kit;
#[cfg(test)]
mod tests_knock;
#[cfg(test)]
mod tests_ladder;
#[cfg(test)]
mod tests_lend;
#[cfg(test)]
mod tests_order;
#[cfg(test)]
mod tests_pick;

pub use bar::{Bar, SLOTS};
pub use carry::Carried;
pub use item::Item;
pub use kept::Kept;
pub(crate) use kit::{kit, unkitted};
pub use lend::{Lent, Out};
pub use load::{Burden, capacity, pace};
pub use make::cost;
pub use notice::Notice;
pub(crate) use notice::{fade, fading};
pub use pick::{Forage, Foraged, HarvestTarget, Hewn, Knock, Knocked, mode, ore};
pub(crate) use pick::{
    chop::handle_chop, crack, debris, dig::handle_dig, hold::gather, jolt, picking, split::split,
    tier,
};
pub(crate) use save::{load, store, weigh};
pub use slot::{BAR_SLOTS, COLUMNS, GRID_SLOTS, MAX_SLOTS, STACK_MAX, SlotEntry, TOTAL_SLOTS};
pub use words::{called, mineral_name, noun};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::craft::armor::Armor;
use crate::craft::build::{Book, Recipe, Stock};
use crate::craft::gun::Gun;
use crate::craft::matter::{Bag, Material, Stuff, WoodKind};
use migrate::units_from_mass;
use tune::CRUMB;

/// A heap of one material.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Stack {
    /// Where it came from.
    pub stuff: Stuff,
    /// Its numbers, treatments included, as read where it was taken.
    pub material: Material,
    /// Mass carried, in kilograms.
    pub mass: f32,
}

/// Everything the robot carries: 6 hotbar slots, 24 pack slots, backpack rows, tools and firearms.
#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pack {
    /// The made tools.
    pub items: Vec<Item>,
    /// Crafted firearms referenced by id from `grid`.
    pub guns: Vec<Gun>,
    /// Crafted armor pieces referenced by id from `grid` or `equipped`.
    pub armors: Vec<Armor>,
    /// Equipped armor ids indexed by [`crate::craft::armor::ArmorSlot`].
    #[serde(default, with = "slot::serde_equipped")]
    pub equipped: [Option<u32>; 4],
    /// Compatibility grouped view of materials in `grid`.
    pub stacks: Vec<Stack>,
    /// The hotbar selection (`held` index and tool-id slots synced from `grid[0..6]`).
    pub bar: Bar,
    /// The backpack worn on the back, which adds its rows to `grid`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backpack: Option<Bag>,
    /// Sparse slots: `0..6` hotbar, `6..30` pack grid, then the backpack rows.
    #[serde(with = "slot::serde_grid")]
    pub grid: Vec<Option<SlotEntry>>,
    /// The id the next made tool or gun gets.
    pub next: u32,
    /// The tools that are out in the world: thrown and not picked up yet.
    pub out: Vec<Out>,
    /// True once the pack was given the starter kit.
    pub kitted: bool,
    /// The recipes learnt, made and tracked.
    #[serde(default, skip_serializing_if = "Book::is_empty")]
    pub book: Book,
}

impl Default for Pack {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            guns: Vec::new(),
            armors: Vec::new(),
            equipped: [None; 4],
            stacks: Vec::new(),
            bar: Bar::default(),
            backpack: None,
            grid: vec![None; TOTAL_SLOTS],
            next: 0,
            out: Vec::new(),
            kitted: false,
            book: Book::default(),
        }
    }
}

impl Pack {
    /// Adds up to `stack.mass` kilograms within `room` into discrete grid slots, returning added kg.
    pub fn stow(&mut self, stack: Stack, room: f32) -> f32 {
        self.ensure_grid();
        let kept = stack.mass.min(room.max(0.0));
        if kept < CRUMB {
            return 0.0;
        }
        let unit = stack.stuff.unit_mass().max(1e-4);
        let units = if room >= 1.0e9 {
            units_from_mass(&stack.stuff, kept)
        } else if kept < unit && room >= stack.mass {
            1
        } else {
            ((kept + CRUMB) / unit).floor() as u16
        };
        if units == 0 {
            return 0.0;
        }
        let added = self.add_stack(stack.stuff, stack.material, units);
        f32::from(added) * unit
    }

    /// Takes `mass` kilograms of `stuff` from discrete grid slots, returning false when short.
    pub fn take(&mut self, stuff: &Stuff, mass: f32) -> bool {
        self.ensure_grid();
        if mass < CRUMB {
            return true;
        }
        let unit = stuff.unit_mass().max(1e-4);
        let want = ((mass - CRUMB) / unit).ceil().max(1.0) as u16;
        self.take_count(stuff, want)
    }

    /// Keeps a made tool in the first free hotbar or pack slot and returns its id.
    pub fn keep(&mut self, recipe: Recipe, materials: Vec<Material>) -> u32 {
        self.ensure_grid();
        let id = self.next;
        self.next = self.next.wrapping_add(1);
        self.items.push(Item {
            id,
            recipe,
            materials,
        });
        if let Some(slot) = self.grid.iter().position(Option::is_none) {
            self.grid[slot] = Some(SlotEntry::Tool(id));
        }
        self.sync_views();
        id
    }

    /// Returns the materials usable by the procedural tool solver.
    pub fn stock(&self) -> Vec<Stock> {
        let usable = |s: &Stack| {
            matches!(
                s.stuff,
                Stuff::Tissue { .. }
                    | Stuff::Mineral(_)
                    | Stuff::Wood(WoodKind::Log | WoodKind::Plank | WoodKind::Stick)
            )
        };
        self.stacks
            .iter()
            .filter(|s| usable(s))
            .map(|s| Stock {
                stuff: s.stuff,
                material: s.material,
                mass: s.mass,
            })
            .collect()
    }
}
